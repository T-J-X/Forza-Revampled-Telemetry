# ApertureNine: research note

Build #53, catalog row 34, category Liquid Glass, Target `concept`, family Modern Digital 2027, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with numpy (`python3 -I`) from the stated inputs, with the numbers shown; **Our reading** means a judgement or proposal of this note, not a fact from a source. Anything not confirmed is marked **unconfirmed** with what step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind the lens elements; the blades are black metal (category note).

## 0. Step 1 completed ahead (orch-liquid-glass, 2026-12-01)

Done by the Liquid Glass orchestrator ahead of this dash's own thread, so the thread can start at the board, assets and code. Labels as in the header: **Cited** (read today, with link), **Computed** (inputs and numbers given; short node scripts, no repo code), **Our reading**. Where this section and §1 to §10 differ, this section wins.

### 0.1 What was checked and changed
- **Re-read today (Cited):**
  - [Canon Camera Museum, RF15-35mm](https://global.canon/en/c-museum/product/rf484.html): "9 (circular aperture)", 16 elements in 12 groups, 82 mm, September 2019; also minimum aperture 22, 840 g.
  - [Canon Camera Museum, EF-M32mm f/1.4 STM](https://global.canon/en/c-museum/product/ef470.html): "7" blades (photo 3's lens).
  - [Wikipedia, Diaphragm (optics)](https://en.wikipedia.org/wiki/Diaphragm_(optics)): wide open the blades recess and "the interior edge of the lens barrel" becomes the iris; "curved blades improve the roundness"; an odd count gives twice as many spikes; most lenses have "between five and ten blades".
  - [Wikipedia, Entrance pupil](https://en.wikipedia.org/wiki/Entrance_pupil): the image of the stop, "usually a virtual image", N = f / EN.
  - [Nikon, NIKKOR Z 85mm f/1.8 S](https://imaging.nikon.com/lineup/lens/z-mount/z_85mmf18s/): "9 (rounded diaphragm opening)".
  - [Cosina](https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/): boomerang blades for manual lenses, sickle blades for auto-diaphragm lenses, "tucking the last blade underneath the adjacent blades". The page gives no blade finish; its photos do (0.4).
  - [US 3,055,282](https://patents.google.com/patent/US3055282A/en): Agfa, Carl Baur and Erich Burger, priority 1958-09-22, published 1962-09-25. Pivot axes "parallel to the optical axis"; a rotary adjusting ring; "the inner diameter of the stationary ring 3 determines the size of the maximum aperture". The housing's inner radius over the maximum-aperture radius "is preferably 1.55 and a maximum of 1.8".
  - Leica Summilux-M 50 f/1.4 ASPH.: 11 aperture blades (the en-SE technical page, as shown by search; the en-int page did not render its specs to the fetch tool).
  - The Commons pages of all 13 photos (licence, size, description), through the Commons API.
- **Not re-read today:** Canon Snapshot, Canon Europe and B&H answered 403. The Zeiss PDF is 12.8 MB, past the fetch limit, and its text is glyph-coded. Their lines keep the 2026-11-28 reading. Zeiss's numbers were re-computed instead (next point), and photo 11's Commons description confirms one stop = area × 2.
- **Re-computed (Computed, 90,000 directions):** every row of §4.1 (inscribed 128.000, corner 130.820, max/min 1.02203 at e 72; 1.28771 stops by radius, 1.26657 by area; corner turn 14.145°); e 36 adds inscribed 164.000, corner 165.792. §4.3 (swing 13.338°, turn 6.669° at e 72). The `ribbon` overshoot (0.1524%). The magnifier's paraxial content radii (173.91 and 111.30 at ×1.15). One MgF₂ quarter wave on BK7 (1.284%); uncoated BK7 4.22%, n 1.9 9.63%, sapphire 7.70%. All match the note and B6.
- **Corrected in place** (each marked "corrected 2026-12-01"):
  - §2 photos: 3 is a seven-blade lens; 4 is a drone camera with about five blades; 6 shows two stops, not every stop; 7 is a photo of a six-blade Pentacon at two stops, not a diagram; 8 is the diaphragm unit taken out of the lens; 10 is a CAD loop of 30 frames; 11 is a seven-blade Nikkor at six stops.
  - §4.5 ghosts: **276**, not 496. The RF15-35's 16 elements sit in 12 groups, so it has 24 air-glass surfaces if every group is air-spaced, and 24 · 23 / 2 = 276 (**Computed**). The 496 counted cemented faces as air-glass.
  - §5: `fuel` (byte 288) and `distance_traveled` (292) are decoded at the documented field order only. The golden packets hold 0 there and real-game check C has not run, so neither offset is confirmed. There is no `race_progress` struct. `Signals` carries no boost: read `input.telemetry.boost_psi` (golden-covered).
  - §6 gears: raw 0 is R, 1 to 10 are forward gears, anything else is N (`Gear::from_raw`; the golden packets send 11 for neutral). No gear above 10 exists. Gear "10" does not fit (0.2, finding 6).
  - §8: the multilayer stack is now in the kit on the CPU (`optics::multilayer`, `Layer`, `multilayer_colours`; optics.md §9 "Multilayer stacks" names this dash). Only a shader term is missing. The prebuild swatch is only a baked-light picture (0.2, finding 2).
  - §9 items 2, 3 and 8: answered in 0.2 and 0.7.

### 0.2 Findings that change the design
1. **Real blades are matte, not brushed.** Every macro (photos 3, 4, 14a to 14c) shows thin, fine-grained matte black or dark grey blades. The turned grain is on the barrel (2, 4, 14b), and the bright parts are the steel pins (14a, 14b). A brushed lobe on the blades reads as jewellery, not as a camera. **Recommended (Our reading):** near-black matte blades whose edges catch the light; the brushed lobe moves to a lathe-turned retaining ring. There the kit's `Brushed { grooves: Grooves::Concentric(c) }` draws "a crisp line through its centre towards the light" (optics.md §7, brushed metal). That line swings round the ring with lateral G: the brief's travelling highlight, now from real physics.
2. **The prebuild swatch adds nothing the kit cannot do live.** Its `_normal`, `_rmh` and height maps hold one value in every pixel: normal (0.5, 0.5, 1.0), rmh (0.3, 1.0, 0.909) (**Computed** by streaming the 4096² PNGs: 100% zero bytes after the row filters). Its material (roughness 0.3, anisotropy 0.85) is exactly `Brushed::from_principled(0.3, 0.85, …)`: 0.1857 across, 0.0436 along (paint.rs doc). Its beauty pass has the light baked in, so it cannot follow the G-driven light. Do not ship it on the blades.
3. **The skeleton must change** (coordinator, 2026-12-01; CATALOG "Tell it apart"). The brief's numbered 300° ring, with blade 1's tip as the pointer, is an arc round a centred gear: the skeleton the catalog briefs of DichroicLouvre, LumenEtch and FibreOpticCorona share. A camera iris never spins either: its polygon turns 6.67° at most (§4.3), and only its drive ring turns far (photo 10). **Recommended (Our reading): the iris itself is the tach, read by how far it has closed.** Nothing travels round the rim; the motion is radial, plus the 6.67° turn. The numbered ring and the blade-tip pointer are dropped, and with them the "Porsche 992.2 shift-at-12" reference. Layout in 0.8.
4. **The pinwheel is the iris's signature, and its geometry is exact.** Each corner of the opening carries one blade's arc on outwards as a visible seam until it meets the fixed stop at r 200. On disc k (centre e from the axis, radius R_b 200) the seam ends where cos φ = e / (2 R_b). **Computed:** at e 18 the seam runs from r 183.0 to 200 over 72.6° of azimuth; at e 36 from r 165.8 over 75.2°; at e 72 from r 130.8 over 80.4°. At idle (e 0) all nine lie on the stop circle and vanish. So as the revs rise a nine-armed pinwheel unfurls out of a plain circle, as photos 1, 2, 3 and 10 show. No other dash in the category has it.
5. **A black hole in black blades cannot be seen at a glance.** On the OLED the opening and the blades are both off pixels, and 1 px edges are weak in peripheral vision. The look on black is photo 6: light behind the opening. **Recommended (Our reading):** a dim light under the iris (palette `primary`, rank 3 at half strength) shows only through the opening, and the gear sits on a black core (r 112, alpha 0.92). The lit ring runs from r 112 out to the opening: 88 px wide at idle, 16 px at the shift rpm, an area 6.51 times smaller (**Computed**). Its brightness rises as it narrows (an auto-exposure, capped), so the thinnest ring is the brightest, and at idle it stays at or under 20% luminance (the static burn-in rule). The board decides; the brief's edge-only look is the fallback.
6. **Gear "10" does not fit at cap 200.** Measured from `SairaCondensed-ExtraBold.ttf` (cap height 688 units): "10" has a half-diagonal of 149.7 px against the r 128 clamp; cap 160 gives 119.8 px. Single glyphs fit: "8" 119.7, "4" 118.9, "N" 118.2, "R" 118.5 (**Computed**). Draw two-digit gears at cap 160 (DGM14).
7. **The coating colour is interference, which the category's colour list does not name.** The green, violet and peach reflections in photos 1 and 3 are multicoat interference. The kit can compute it (`multilayer_colours`), but `OpticalGlass` has no coating term. Default: uncoated sapphire (R₀ 7.70%). The coating is an option for the board and the category lead.

### 0.3 What stays open
- Real-game check C for `fuel` (288) and `distance_traveled` (292). Both feed only optional proposals (film counter, focus scale). Every core input is golden-covered: rpm, idle and max rpm, gear, speed, acceleration, boost and the race flag.
- Real iris timings. Photo 5 is a video and was not timed (no frame tool used on this PC today). Photo 10 is a CAD loop, not a timing source. The dash's springs come from the tokens anyway.
- Whether rounded blades stay round "to about two stops down": still not found on a maker page.
- Gossen Lunasix: search results show a needle meter with a calculator dial, which a ladder does not resemble. The brief's ladder is an in-camera exposure scale (Our reading). No primary page was read today.
- Canon Snapshot, Canon Europe, B&H and the Zeiss PDF were not re-read (403, or too large).
- The polygon turn (B8) is seen in photo 11 (the corners sit at different angles at each stop, by eye), not measured.
- Kit, optional: no coating term on `OpticalGlass`; no exact iris outline shape (0.6).
- For the family lead: `docs/design/families/modern-digital.md` gives its glass pod "tint alpha 44, light-driven rim, inner rim, crescent", which the category's glass rule forbids for this dash.

### 0.4 Photos fetched
15 images in `D:\FH6\dashes\aperture_nine\references\` with `SOURCES.md` (file, source URL, licence, size, what it shows). Photos 1 to 13 (12 files; 5 is a video) came from Wikimedia Commons on 2026-11-28 and were copied here today after their byte sizes were matched to the Commons originals. Photos 14a to 14c are Cosina's own assembly photos, fetched today (reference only, never shipped). Each was opened and looked at. Best targets: **1** for the benchmark and the pinwheel, **3** for the blade finish and coating colours, **6** for the look on black (a lens lit from behind, white engraving), **11** for how the opening changes stop by stop, **14b** for the turned barrel and the tucked blades.

### 0.5 Golden inspection (DESIGN_BAR §1)
Looked at the `02_mid_cruise` golden of each benchmark in `tests/golden/images/`, plus `LiquidGlass_03_redline_strobe` and `VisionSpatialGlass_02_mid_cruise`.
- **LiquidGlass:** take the dark-field rims from one studio, a dome that magnifies (its gear dome is the law the front element uses), the black core under the numeral and showing by growing thickness. Do not copy its row of capsules, the rev rod with its bead, the cabochon strip or a lit rim round every piece; this dash has one big lens.
- **PorscheAnalog:** take rendered hardware depth: its glossy black bezels with real specular are the model for the lens barrel and name ring. Do not copy dial faces, numeral rings, needles, the orange hub or the row of five dials.
- **BoschDdu:** take tabular discipline: speed in fixed cells, quiet labels, one strict alignment line (here the lens's equator). Do not copy the housing, the tiles or the arc round the rpm digits.
- **Gt7HoodPro:** take "dark until it matters": the pills stay dark until the shift window, nothing is boxed. Do not copy the horizontal bar, the car silhouette or the boost gauge.
- **RetroCyber:** take light that behaves as a physical emitter (here the light behind the iris). Do not copy segments, scanlines, the VFD cavity or the stepped chevron tach.

### 0.6 Reuse gate (`kit-and-prebuild-reuse-gate`)
- `KPR1`: yes. `assets/clusters/aperture_nine/prebuild/manifest.json` and `README.md` list one item, `brushed_black_titanium_blade` (4096² swatch + `_normal` + `_rmh`, master in Drive `aperture_nine/prebuild/swatches/`, a copy in `D:\FH6\dashes\aperture_nine\masters\google-drive\`). `sheet.png` shows a horizontal linear brush. No sprites, no computed maps.
- `KPR2`: yes. Mapped to `crates/fh6-kit`:
  - front element: `OpticalGlass::new(&Dispersion::SAPPHIRE)` with `Profile::magnifier(240, 1.15, 1.7682)` (H 131.5, base 0) on a `Shape::Circle`. Its faces stay under 22° out to r ≈ 142 (**Computed**), so the gear's area mirrors black. Place the iris in the content plane with `contact_image_radius` (paraxial 173.9 and 111.3; trace the exact radii at build) — yes;
  - environment: `Environment::Map` of the pilot's `assets/clusters/liquid_glass/studio_env.png` (4096², present), `Environment::Studio` as fallback — yes;
  - blade edges and the nine seams: `Shape::Arc` (exact arcs of circle k: centre c_k, radius 200, corner to corner, and corner to the stop) painted `OpticalGlass::metal(Conductor::chromium())` with a 2 to 3 px bead profile and a satin roughness. `glass_field` evaluates glass and metal on every basic shape, Arc and Polygon included (`sd_basic` in `shape.wgsl`) — yes;
  - opening (for the light clip): `Shape::Polygon` of the nine arcs tessellated on the CPU into a fixed array (about 9 × 16 points, no allocation) — yes;
  - turned retaining ring: `OpticalGlass::metal(Conductor::chromium())` with `brushed: Some(Brushed::from_principled(0.3, 0.85, Grooves::Concentric(c)))` on a full-ring `Shape::Arc` — yes;
  - shift ring and the nine touch points: a 1 px `Shape::Circle` stroke and nine short `Shape::Arc`s, drawn under the glass — yes;
  - light under the iris: `Gradient::radial` clipped by the opening polygon; the black core by `pool::Pool` or `glass_plate::dimming_pad` — yes;
  - motion: `anim::Spring` (`ribbon` for e, `snap` for the upshift re-open, `light`, `parallax`), `Hysteresis` for the ladder and readouts, `StrobeClock` for the pills — yes;
  - text: MTSDF from `assets/fonts/` (Saira Condensed 600 and 800, Barlow Semi Condensed 600, Titillium Web 600, all present) — yes;
  - logo or name: `logo::CarLogo` through `common::label::logo_zone` — yes;
  - **missing, all optional:** (a) a coating term on `OpticalGlass`, a per-angle RGB reflectance table baked from `optics::multilayer_colours` and used in place of F_c in `optic_glass` (shared with SapphireMystery's open item); (b) an exact iris outline, `Shape::Iris { center, radius, offset, blades, turn }` with SDF max_k(|p − c_k| − R_b), so the light clip and a blade bevel need no tessellation; (c) stop-shaped ghost reflections, only for the ghost-sweep idea of §7. The diffraction star is not needed (the sunstar is not recommended).
- `KPR3`: yes. From `crates/fh6-clusters/src/common/`: `ShiftLights` and `shift::draw_strip` (15 pills, straight), `HeroGear`, `TabularSpeed` with `draw_unit`, `VirtualLight`, `signed_bar::SignedSource::LongitudinalG` for the ladder's value (its ticks are drawn in the module: a meter is ticks, not a bar), `label::logo_zone`, `label::shy` (the boost readout), `label::micro_label`. `housing.rs`: no housing (frameless concept). `review.rs`: the four standard states. Not used: `needle_dial`, `tach`, `gball` (no arc, no hand, no ball).
- `KPR4`: yes for planning. `tools/asset-forge/src/hero/` has what the barrel needs: `Part::ring`, `Part::lathe`, `geom::ring`, `mat::spun` (turned), `mat::anodised` (bead finish), `mat::polished` (pins), `mat::ink` (engraving). `geom::blade` is a dauphine needle, not an iris blade, so the blades stay analytic. `recipes/aperture_nine.rs` is the empty registered stub.
- `KPR5`: yes. Departures written: matte blades instead of the swatch (finding 2), the iris drawn as exact arcs (no new kit shape needed), no Blender blade mesh (blades move every frame), and the optional kit items above with their reason.
- `KPR8`: yes for the prebuild swatch: vetted as data, rejected for the blades (finding 2). The 4096² beauty was not opened at 1:1 (68 MB, the PC is short of RAM): NOT ASSESSED for its grain.
- `KPR6`, `KPR7`, `KPR9`: NOT ASSESSED (closing items; no code, recipe or ComfyUI job yet).

Bespoke assets (CLUSTER_PROMPT "Asset rules": one ComfyUI and one Blender asset, both visibly used). **Proposed (Our reading):**
- **Blender:** the lens barrel as rendered hardware at three key azimuths with normal and rmh passes: the name ring with white engraved lettering (the driver's name or the car's, as lens makers engrave theirs; photos 1, 6, 7, 11), the fixed stop's edge and the black anodised barrel. Kept at or under 20% luminance, as static parts must be. The live turned ring, blades and glass draw over it.
- **ComfyUI:** a bespoke studio panorama (a soft window and softbox, as photo 2's front element mirrors) on the cyclorama of this dash's own environment map, baked through the pilot's recipe. It shows as the front element's reflections. Prompt the raw scene only (KPR9).

### 0.7 Sibling check (CATALOG "Tell it apart")
| Dash | Skeleton (where ranks 1 to 3 sit) and hero object | Shares a skeleton with ApertureNine (as proposed)? |
|---|---|---|
| LiquidGlass | a horizontal row: rev rod and 16 cabochons across the crown, gear dome centre, speed capsule left, data capsule right | no |
| VernierLoupe | a straight 1200 px rail across the crown with a sliding round loupe; gear in a fixed lens below; speed left | no |
| ShibuyaChromaticPrisma | an asymmetric line: slit left, beam into a triangular prism at X 1920, colour fan out to the right | no |
| SapphireMystery | a round, empty dial at X 1920: 48 lume dots on a circle, one floating lance sweeping round, the gear under a centre cabochon, the speed inside the dial at 6 o'clock | **closest**: also round at X 1920 with the gear in the middle (see below) |
| DichroicLouvre | now two louvre towers at the envelope's edges (its 0.6); the catalog's arch of fins round the gear is dropped | no |
| LumenEtch | a 200° etched arch round the gear on a slab, light rising from the bottom | brief: arc round a centred gear; ApertureNine no longer is one |
| FibreOpticCorona | 96 fibres fanning from a ferrule that holds the gear to a 210° arc | brief: arc round a centred gear; ApertureNine no longer is one |
| VisionSpatialGlass | a triptych of panes at four depths, blade on top | no |
| VisionPetals | a flower of clear glass discs, one per gear, opening with rpm | no: its discs are clear, overlap and count the gear; ApertureNine's blades are opaque, fixed at nine, and the hole between them is the reading |

**What keeps ApertureNine apart (Our reading):**
- **It is read radially, by area.** Every sibling with a centred gear reads its rpm round an arc (fins, etch lines, fibres, a lance). Here nothing moves round the rim: a closed lens body whose hole tightens on the gear. The only angular motion is the true 6.67° polygon turn.
- **Its figure is a pinwheel in a solid lens.** At thumbnail size: a black disc of nested rims with nine curved seams and a lit nonagon ring hugging the gear. SapphireMystery at the same size: an empty circle of dots with one hand.
- **Its readouts sit on the lens's equator, outside it.** Speed and the ladder to the right, the boost readout and the name to the left, all on the horizontal line through the gear: a circle on a horizon line (⊖). SapphireMystery keeps its speed inside its dial below the gear. LumenEtch, FibreOpticCorona and DichroicLouvre's brief put the speed on the left and a tyre figure under the gear.
- **Against VernierLoupe and ShibuyaChromaticPrisma:** no rail, no sliding part, no beam and no asymmetric line. The only straight element is the pill strip, which nearly every sibling has and which identifies none of them.

### 0.8 Board brief
Local 4K px around the cockpit anchor (1920, 1835), x right, y down. The envelope is **1440 × 560**, x −720 to +720 and y −320 to +240 (`Layout`, `crates/fh6-kit/src/cluster.rs`; `docs/design/TOKENS.md`), not the research brief's 1440 × 420. Angles clockwise from 3 o'clock. Sizes are **Computed** from these numbers and are proposals for the board (**Our reading**); the ranks are the brief's.

**Skeleton: a lens on a horizon line.** One lens at X 1920 whose iris closes on the gear as the revs rise; the readouts sit left and right on the line through its centre; a straight pill strip above.

| Rank | Zone | Size and place (local px) | Notes |
|---|---|---|---|
| 1 | Shift pills | 15 pills of 40 × 24 on a 49.33 px pitch, x −370..+370, y −318..−294 | Straight, outside-in, dark until the shift window; the only thing that strobes (10 Hz from the shift point, starting lit; 2 Hz breath in reduced flash). |
| 1 | Gear | Saira Condensed 800, cap 200 (cap 160 for "10"), centred on the lens centre C = (0, −20); black core r 112, alpha 0.92 | Drawn after the glass, so undistorted. Half-diagonal ≤ 119.8 px against the r 128 clamp. |
| 2 | Speed | Saira Condensed 600, cap 112, three tabular cells (239 px), centred (+420, −20): x +300..+540, y −76..+36; unit in Titillium Web 600 caps, 22 px, right of the digits | 420 px from the gear, inside the 460 px limit; 44 px clear of the name ring. Ghost 8s off (the family's choice for the board). |
| 3 | Iris | Opening r 200 at idle to r 128 at the shift rpm: R_b 200, e = 72 · t, t = clamp((rpm − idle) / max(shift − idle, 100), 0, 1), `ribbon` spring; polygon turn 6.67° · t | Nine edge arcs and nine seams as exact `Shape::Arc`s, matte metal catching the light. Clamped at r 128 above shift, so it cannot shiver on the limiter. |
| 3 | Light under the iris | Radial light from r 112 to the opening, palette `primary`, brightness rising as the ring narrows, capped; ≤ 20% at idle | Finding 5. `shift` colour, steady, from the shift rpm. |
| 3 | Shift ring | 1 px etched circle r 128 on the back of the front element (drawn under the glass), ≤ 20% luminance; nine 12 px touch arcs at the blades' azimuths | The touch arcs light steady in `shift` while above shift: "nine edges kiss the shift ring" (§4.4). |
| hardware | Lens body | Fixed stop edge r 200; turned retaining ring r 206..240 (`Grooves::Concentric`); front element R 240 (×1.15 sapphire magnifier); name ring r 240..256 with engraving. Top y −276, bottom y +236 | The Blender barrel plate under the live parts. Static rims ≤ 20% luminance. |
| 4 | Light-meter ladder | 13 ticks over 260 × 40 centred (+420, +100), ±1.5 g in 0.25 g steps, a taller centre tick; labels "−", "0", "+" in Titillium Web 600, 22 px, at y +140 | Right = acceleration in `go`, left = braking in `warning`; the lit tick on `Hysteresis`. Directly under the speed. |
| 4 | Boost (exposure compensation) | "+0.8" in Saira Condensed 600, cap 72, with "BAR" in Titillium Web 600 22 px, centred (−420, −20) | Shown only above 0.05 bar (`label::shy`); bar = psi × 0.0689476. Optional companion: a shy tabular rpm readout in the same slot style. |
| 5 | Logo or name | 220 × 80 centred (−420, +100) | Brand, driver name or both (`label::logo_zone`); a square emblem up to 80 px (AHP11). ≤ 20% luminance. |

Everything fits inside x −530..+660, y −318..+236.

States to draw (cockpit only):
- **01 idle:** e 0. The opening is a plain circle r 200 (the stop); no seams; the light ring 88 px wide at its dimmest (≤ 20%); gear N or 1; pills dark; light at rest (upper left), so the turned ring's highlight line points up and left.
- **02 mid cruise:** t ≈ 0.5, e 36: inscribed r 164, corners r 165.8, nine soft corners; the pinwheel half unfurled (seams from r 165.8 to 200 over 75.2°); polygon turned 3.33°; the light ring about 52 px wide and brighter; a few pills lit.
- **03 redline strobe:** e 72 and clamped: the flats touch the r 128 shift ring and the nine touch arcs are lit in `shift`; the light ring is a 16 px `shift` ring; the full pinwheel (seams from r 130.8 over 80.4°); pills on their lit frame. The gear keeps its colour.
- **04 drift braking:** revs falling (t ≈ 0.35); the light swung 25° at 1.5 g, so the turned ring's highlight line and the lit blade edges have moved round; parallax offsets gear 0, blades −2, ring −4 px; the ladder lit left in `warning`.

**The glass rule, applied.** The front element is clear `OpticalGlass` only: sapphire, n 1.768, uncoated by default. No frost, no flat tint, no painted rim, no fresnel band, no texture inside the glass. Its outline shows only where it mirrors the studio (dark-field). Colour comes only from the light under the glass (the light ring, the shift ring, the pills), from absorption (none planned), or from dispersion at its rim (under a pixel). The blades and the barrel are metal, not glass: their highlights come from `OpticalGlass::metal` and the kit's studio, never painted lines. A coating's interference colour stays an option for the board (finding 7).

### 0.9 What the build thread can skip
- The reference pass and the photo fetch: done (15 images, `SOURCES.md`). Copy them to the Drive `references` folder when Drive is reachable.
- Re-checking §1's quotes, §4's numbers and the kit APIs named in 0.6: done today, with the exceptions listed in 0.3.
- The 5-golden inspection, the reuse gate `KPR1` to `KPR5` and the sibling check: done above. Re-answer them only if the board changes the skeleton.
- The prebuild swatch: vetted and not to be used on the blades.
- §9 items 1, 2, 3, 7 and 8: answered (option A with the shift ring; no spinning pointer; matte blades; the references line; the sibling check).
- Any Blender blade mesh and any diffraction-star sprite: not needed.

Still for the thread: the board (0.8) and its choices (the light ring, the coating, the optional rpm readout), the Blender barrel plate and the ComfyUI panorama, the catalog wording change of §4.4 and §9 item 1 (through the coordinator), and everything from step 2 on.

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
| B8 | The polygon turns a few degrees as it closes, because each blade swings on its own pin. | **Our reading** from the pivot geometry (§4.3). (corrected 2026-12-01) Photo 10 is too coarse to measure it; photo 11 shows the corners at different angles at each stop, by eye. Photo 5 was not timed. Still not measured. |

**Catalog references checked.**
- "Leica Summilux 9-blade iris diaphragms": the current Summilux-M 50 f/1.4 ASPH. lists "Number of aperture blades 11" (**Cited**, [Leica spec](https://leica-camera.com/en-int/photography/lenses/m/leica-summilux-m-50-f14-asph-black/technical-specification)). The References line should name a lens that really has nine blades; the Canon above, or the NIKKOR Z 85mm f/1.8 S, "9 (rounded diaphragm opening)" (**Cited**, [Nikon](https://imaging.nikon.com/lineup/lens/z-mount/z_85mmf18s/)). Older Summilux versions: **unconfirmed**.
- Zeiss Otus 1.4/55: its datasheet does not state a blade count (**Cited**, [Zeiss datasheet](https://www.zeiss.com/content/dam/consumer-products/downloads/photography/datasheets/en/otus-lenses/datasheet-zeiss-otus-1455.pdf)); not used.
- Hasselblad leaf shutters: a leaf shutter sits "within a lens assembly" and opens its leaves fully for the exposure time, then shuts (**Cited**, [Wikipedia, Shutter](https://en.wikipedia.org/wiki/Shutter_(photography))). It is a different mechanism from the iris; the brief uses it only as a metaphor for the upshift snap, which is fine.
- Gossen Lunasix exposure meter and the textbooks named in this thread's task (Kingslake, Smith): not read; **unconfirmed**. Wikipedia cites Kingslake's *A History of the Photographic Lens* (1989) for the iris's history. (corrected 2026-12-01) Search results describe the Lunasix 3 as a needle meter with a calculator dial, not a ladder; the brief's ladder is an in-camera exposure scale (Our reading). Still not read from a primary page.

**A better target?** No. A real nine-blade rounded iris seen through real front glass is exactly this dash. Photo 2 (RF 100mm Macro) is a second view with a flatter front element if photo 1's strong dome hides the blades.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: RF15-35mm F2.8 L front element and nine blades | https://upload.wikimedia.org/wikipedia/commons/f/fa/Canon_RF_15-35mm_F2.8L_IS_USM_front_element_and_aperture_blades.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_RF_15-35mm_F2.8L_IS_USM_front_element_and_aperture_blades.jpg) |
| 2 | RF 100mm F2.8L Macro front element and blades | https://upload.wikimedia.org/wikipedia/commons/e/ef/Canon_RF_100mm_F2.8L_Macro_IS_USM_front_element_and_aperture_blades.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_RF_100mm_F2.8L_Macro_IS_USM_front_element_and_aperture_blades.jpg) |
| 3 | EF-M 32mm f/1.4 blades, macro (overlap, edge finish). (corrected 2026-12-01) Seven blades, not nine (Canon lists 7); matte grained blades, coloured coating reflections | https://upload.wikimedia.org/wikipedia/commons/b/be/Canon_EF-M_32mm_F1.4_STM_lens-aperture_blades_PNr%C2%B00803.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_EF-M_32mm_F1.4_STM_lens-aperture_blades_PNr%C2%B00803.jpg) |
| 4 | Hasselblad L3D-100c blades face-on. (corrected 2026-12-01) The DJI Mavic 4 Pro drone's wide camera; about five blades (by eye), stippled matte | https://upload.wikimedia.org/wikipedia/commons/d/d5/Hasselblad_L3D-100c_-_aperture_ar_1to1_PNr%C2%B01261.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Hasselblad_L3D-100c_-_aperture_ar_1to1_PNr%C2%B01261.jpg) |
| 5 | Hasselblad L3D-100c iris closing f/2 to f/22 and back (video) | https://upload.wikimedia.org/wikipedia/commons/0/0d/Hasselblad_L3D-100c_-_aperture_VNr%C2%B00011.webm | [Commons](https://commons.wikimedia.org/wiki/File:Hasselblad_L3D-100c_-_aperture_VNr%C2%B00011.webm) |
| 6 | Minolta 50mm f/1.4 at every stop. (corrected 2026-12-01) Two stops only: wide open (a round disc of light) and a tiny hexagon; a black lens on black lit from behind, the best look on black | https://upload.wikimedia.org/wikipedia/commons/b/bc/16_minolta_50mm.jpg | [Commons](https://commons.wikimedia.org/wiki/File:16_minolta_50mm.jpg) |
| 7 | One lens at several stops. (corrected 2026-12-01) Photos, not a diagram, of a six-blade Pentacon auto 1.8/50 at f/2.8 and f/16 | https://upload.wikimedia.org/wikipedia/commons/d/d7/Apertures.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Apertures.jpg) |
| 8 | Five straight blades, a hard pentagon (the look to avoid). (corrected 2026-12-01) The diaphragm and drive unit taken out of the lens | https://upload.wikimedia.org/wikipedia/commons/8/8a/Aperture_in_Canon_50mm_f1.8_II_lens.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aperture_in_Canon_50mm_f1.8_II_lens.jpg) |
| 9 | Pentacon 135mm, 15 blades | https://upload.wikimedia.org/wikipedia/commons/8/8c/Prntacon-lens-diaphragm.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Prntacon-lens-diaphragm.jpg) |
| 10 | Iris animation: blades on pins, polygon turning. (corrected 2026-12-01) A grey CAD loop, 30 frames at 0.24 s: a slotted drive ring turns far while the blades swing in; the polygon turn is too small to measure here | https://upload.wikimedia.org/wikipedia/commons/4/48/Iris_Diaphragm.gif | [Commons](https://commons.wikimedia.org/wiki/File:Iris_Diaphragm.gif) |
| 11 | A lens at large and small aperture (the entrance pupil). (corrected 2026-12-01) An AF NIKKOR 50mm f/1.4 D backlit at six stops, f/1.4 to f/8: round wide open, a seven-sided polygon from f/2 | https://upload.wikimedia.org/wikipedia/commons/f/f8/Lenses_with_different_apertures.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lenses_with_different_apertures.jpg) |
| 12 | Entrance pupil diagram | https://upload.wikimedia.org/wikipedia/commons/0/03/Entrance_pupil_-_4%2C_2024-07-18.png | [Wikipedia](https://en.wikipedia.org/wiki/Entrance_pupil) |
| 13 | Laser beam through an iris (edges lit edge-on) | https://upload.wikimedia.org/wikipedia/commons/8/82/750nm_laser_beam_passing_through_an_iris_diaphragm.gif | [Wikipedia](https://en.wikipedia.org/wiki/Diaphragm_(optics)) |
| 14 | Boomerang and sickle blades, hand assembly | page figures | [Cosina](https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/) |
| 15 | Patent figures: control and aperture blades on pins | page figures | [US 3,055,282](https://patents.google.com/patent/US3055282A/en) |

Drive `references` folder: https://drive.google.com/drive/folders/1lh33kc6Uv7LRUsNQyqD6CoaoVQDBbzCp (inside `aperture_nine`, folder ID 1EyElb299-wefcuWdG5BEMBX9JNf3rNgQ). It holds `SOURCES.md` with all 15 entries; 13 have direct image URLs for the PC to fetch. No image bytes were saved from here. (corrected 2026-12-01) The PC now holds 15 images in `D:\FH6\dashes\aperture_nine\references\` with a checked `SOURCES.md`: photos 1 to 4 and 6 to 13, and photo 14 as three Cosina photos (14a to 14c). Photo 5 is a video and photo 15 exists only as a PDF, so neither was fetched.

## 3. How the real thing behaves, with motion notes

A camera iris has only two motions: the blades swing together on their pins, which changes the radius and turns the polygon slightly (§4.3), and that is all. Real timings were not found: Nikon says only that its "electromagnetic diaphragm mechanism provides accurate, stable aperture control" (**Cited**, Nikon above), and Leica's manual ring has "click-stop diaphragm with half-increment lock settings" (**Cited**, Leica above). Step 1 times photo 5 frame by frame (**unconfirmed**). (corrected 2026-12-01) Photo 5 was not timed (no frame tool used on this PC); photo 10 is a CAD loop of 30 frames at 0.24 s, not a timing source. The tokens' springs set the timing anyway. The states below are **Our reading** of how a camera behaves, mapped to the car.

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
With the arc centre on the axis wide open and the pin at radius R_p, a blade swing α moves the centre on a circle round the pin: e = 2 R_p sin(α / 2). The patent puts the housing at about 1.55 times the maximum-aperture radius (**Cited**, US 3,055,282). (corrected 2026-12-01) Precisely: the housing's inner radius over the maximum-aperture radius "is preferably 1.55 and a maximum of 1.8" (re-read today). **Computed** with R_p = 310 (1.55 × 200, **Our reading** for the pin circle):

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

**Ghosts.** Every pair of surfaces makes a ghost image; out of focus it "takes the shape of the iris stop" (**Cited**, Zeiss above). The usual two-reflection count is N(N − 1) / 2 for N surfaces: 496 for the RF15-35's 32 surfaces (**Computed**; the Zeiss formula should be re-read at step 1, the summary seen here was garbled). (corrected 2026-12-01) Only air-glass surfaces count: 16 elements in 12 groups give 24 of them if every group is air-spaced, so 24 · 23 / 2 = **276** (**Computed**). The Zeiss PDF could not be re-read today (12.8 MB, glyph-coded text).

**Tests to assert** (no GPU): inscribed(R_b, e) = R_b − e; corner(200, 72) = 130.8203; max/min(200, 72) = 1.02203; circle at e = 0; 2 log₂(200/128) = 1.28771 and the area count 1.26657; the nine-disc intersection equals the per-sector blade opening for e ≥ 0; the aperture never drops below 128 for any rpm ≥ shift; e = 2 R_p sin(α/2).

## 5. Telemetry mapping

| Visual part | Input (Signals / packet) | Status | Transform |
|---|---|---|---|
| Iris radius | `rpm`, `idle_rpm`, `shift_rpm` | verified (rpm, idle, max); shift_rpm = max_rpm × shift_pct (tokens 0.97, or the OSD's `ShiftPointPct`) | t = clamp((rpm − idle) / (shift − idle), 0, 1); e = 72 t; ribbon spring |
| Polygon turn | same t | derived | 6.67° · t (§4.3), plus whatever the board keeps of the 300° sweep. (corrected 2026-12-01) No 300° sweep: 6.67° · t only (§0.2 finding 3) |
| Ring index, pills | `rpm`, `max_rpm`, `shift_fraction` | verified | 300° ring scaled to the car's max rpm; 15 pills by shift fraction. (corrected 2026-12-01) The ring and its index are dropped; the 15 pills stay, on a straight strip |
| Blade rim colour | rpm ≥ shift_rpm | verified | steady `shift` |
| Gear | `gear` | verified | glyph inside the aperture |
| Speed | `speed` (unit from config) | verified | tabular, cap 112 |
| Light-meter ladder | `g_long` (acceleration_z) | verified | right = acceleration in `go`, left = braking in `warning`, 0 at centre; hysteresis on the lit tick |
| Exposure-comp readout | `boost` (boost_psi) | verified | bar = psi × 0.0689476 ('+0.8 BAR' is 11.6 psi); shown only above 0. (corrected 2026-12-01) `Signals` has no boost field: read `input.telemetry.boost_psi` |
| Light azimuth, parallax | `g_lat` | verified | optics.md §7 light swing; gear 0, blades −2, ring −4 px |
| Film counter (proposal) | `fuel` | decoded, offset confirmed at check C. (corrected 2026-12-01) Decoded at byte 288 by the documented field order only; the golden packets hold 0; check C has not run, so **not confirmed** | frames left = round(36 × fuel); no fallback, hide if fuel is 0 for every car |
| Depth-of-field brackets (proposal) | `rpm`, `gear`, `speed` | derived | the rpm the next gear lands at, rpm × (ratio n+1 / ratio n) from speed ÷ rpm learned live per gear into `[f32; 10]`; MODEL until learned |
| Focus distance scale (proposal) | `race_progress.distance_traveled`. (corrected 2026-12-01) The field is `distance_traveled` (byte 292); there is no `race_progress` struct | decoded, offset confirmed at check C. (corrected 2026-12-01) Documented order only, golden 0, check C pending: **not confirmed** | slow odometer turn; fallback ∫ speed dt from the timestamp |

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
| Reverse / neutral / gear > 10 | `R`, `N`; gear above 10 shows the number, learned table capped at 10. (corrected 2026-12-01) `Gear::from_raw` maps 0 to R, 1 to 10 to forward gears and anything else to N (the golden packets send 11 in neutral), so no gear above 10 exists. Gear "10" at cap 200 has a 149.7 px half-diagonal and clips r 128: draw it at cap 160 (119.8 px) |
| mph and km/h, hp and kW | speed unit from config; power not shown |
| Limiter bounce (about 50 rpm a frame) | iris clamped at r 128 above shift, so it cannot shiver; ring index and pills on `fh6_kit::Hysteresis` |
| Spikes, crashes, huge G | g_long and g_lat clamped to ±1.5 g for ladder and light; spring rejects single-frame rpm spikes |
| Airborne | wheels spin up rpm: iris closes, which is true; no extra effect |
| Stale or paused stream | the app hides the dash |
| Palette extremes, random palettes | blades stay oledBlack; only rims, ring and pills take palette roles; gear keeps 7:1 on the black aperture |
| Font swap | gear must stay inside r 128 at cap 200: half-diagonal ≈119 px leaves 9 px; a wider font needs the cap reduced so the half-diagonal stays ≤ 120. (corrected 2026-12-01) Measured in Saira Condensed 800: "8" 119.7 px (8.3 px left), "4" 118.9, "N" 118.2, "R" 118.5 |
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

**Its kit** (PR #18 branch `origin/claude/project-thread-ib67x9`, `kits.rs` and `assets/clusters/aperture_nine/prebuild/manifest.json`): one Blender swatch, `brushed_black_titanium_blade`, 4096 × 4096 seamless 16-bit sRGB with `_normal` and `_rmh`, material brushed metal colour (0.05, 0.05, 0.055) linear, aniso 0.85, roughness 0.3, clear coat 1.0 at 0.2, linear finish; for "the iris blades' anisotropic lobe (18% luminance at most)". Master in Drive `aperture_nine/prebuild/swatches/`. Real blades are thin black metal (B7) and photo 3 shows their finish: step 1 checks whether a linear brush direction suits a blade that turns (the brush should follow each blade, so the swatch is rotated per blade). (corrected 2026-12-01) The manifest is now in this branch at `assets/clusters/aperture_nine/prebuild/manifest.json`. Photos 3, 4 and 14a to 14c show matte, fine-grained blades, not brushed ones. The swatch's `_normal`, `_rmh` and height maps are one constant value each, so only its baked-light beauty carries the brush, and the kit's `Brushed::from_principled(0.3, 0.85, …)` gives the same lobe live. Not to be used on the blades (§0.2, findings 1 and 2).

**Shared parts it can reuse:** the Liquid Glass pilot's `assets/clusters/liquid_glass/studio_env.png` (dark-field studio for the front element) and the kit's analytic studio as fallback; `Profile::magnifier` for the front element (optics.md §4); the fonts in `assets/fonts/` (Saira Condensed 600/800, Barlow Semi Condensed 600, Titillium Web 600); `common::VirtualLight`; `fh6_kit::Hysteresis`.

LIBRARY GAP: multi-layer anti-reflection coating (a transfer-matrix stack of 3 to 7 layers) in `docs/specs/optics.md` §9 and `fh6_kit::optics`; no size; needed if the board wants the real green / purple multicoat look of B6 rather than §9's single MgF2 layer; the dash thread adds it with the Zeiss source (Blahnik and Voelker 2016). (corrected 2026-12-01) Half closed: optics.md §9 "Multilayer stacks" and `optics::multilayer`, `Layer`, `quarter_wave_stack`, `multilayer_colours` now compute it on the CPU. Still missing: a coating term on `OpticalGlass` that uses a baked per-angle table in the shader. Optional.
LIBRARY GAP: ghost reflections (two-reflection images shaped like the stop) in `docs/specs/optics.md`; no size; needed only for the ghost-sweep gear change (§7); the dash thread, source as above.
LIBRARY GAP: polygon-aperture diffraction star (2N spikes for odd N) in `docs/specs/optics.md`; a 512 × 512 computed sprite at most; needed only for the sunstar shift idea (§7); asset-forge computed map, source Wikipedia Diaphragm (optics) plus a Fraunhofer reference found at step 1.

The lens housing, ring and engraved scales are sized by the board, so they are not gaps.

## 9. Departures and open questions for the board

1. **Round at idle, tangency at shift** (§4.4, option A). The brief's "one perfect circle" at r 128 contradicts the catalog's own maths row (R_b = 200); the catalog row and Signature line need rewording.
2. **The 300° blade-tip pointer.** A camera iris turns only about 7° (§4.3). Either keep the brief's whole-iris spin (label it a design device, not iris physics) or use a real iris and point at rpm with a lit index on the ring. Our reading: the spin makes nine black blades sweep the periphery, the risk the brief itself names; the lit index is calmer. (corrected 2026-12-01) Neither: the numbered ring is an arc round a centred gear, a skeleton three siblings' briefs share. The iris itself is the tach, read by how far it has closed (§0.2 finding 3, §0.8).
3. **Blade finish.** Brief: black-anodised titanium with a brushed lobe. Real blades: thin blackened metal (B7). Keep the lobe ≤18% but check on photo 3 that it reads as a camera blade, not jewellery. (corrected 2026-12-01) Checked: photo 3 and photos 14a to 14c show matte grained blades; the brushed lobe would read as jewellery. Matte blades; the turned grain goes on the retaining ring (§0.2 finding 1).
4. **Coated or uncoated front element** (§4.5): a real lens is coated; the Liquid Glass read needs reflections. Proposal: uncoated outer face, single-layer coated inner face, so the rim lines stay and a faint violet second reflection says "lens".
5. **Front element power** about ×1.15 (§4.5), gear above the glass.
6. **Housing size**: the patent's 1.55 × maximum-aperture radius gives a blade housing of about r 310, which with the 300° ring sets the board's footprint.
7. **References line**: replace "Leica Summilux 9-blade" (now 11 blades) with the Canon RF15-35mm F2.8 L or the NIKKOR Z 85mm f/1.8 S.
8. **Tell it apart from its siblings.** `VernierLoupe` is one lens sliding along a rail (a Cyclops); `SapphireMystery` is an invisible disc carrying floating hands; `LiquidGlass` is glass plates with travelling rim light; `VisionPetals` (Abstract) is overlapping clear-glass discs counting the gear. ApertureNine is the only one with opaque black metal under a single round lens, and its figure is a closing hole, not a moving piece of glass. Keep the blades black and the glass to one element. (corrected 2026-12-01) The full check is §0.7: with the brief's numbered ring the dash shared the "arc round a centred gear" skeleton with LumenEtch, FibreOpticCorona and DichroicLouvre's brief, and it was closest to SapphireMystery. §0.8 gives it its own skeleton: a lens on a horizon line, read radially.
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

**Added 2026-12-01**
- Canon Camera Museum, EF-M32mm f/1.4 STM (7 blades): https://global.canon/en/c-museum/product/ef470.html
- Cosina's assembly photos (photo 14a to 14c): https://www.cosina.co.jp/wp-content/uploads/2021/10/image001-13.jpg, `image003-13.jpg`, `image005-13.jpg`
- Wikimedia Commons API (licence, size and description of photos 1 to 13): https://commons.wikimedia.org/w/api.php
- Repo, read for §0: `crates/fh6-core/src/telemetry.rs` (fuel 288, distance_traveled 292, check C pending), `crates/fh6-kit/src/cluster.rs` (`Gear::from_raw`, `Signals`, `Layout` envelope), `crates/fh6-kit/src/paint.rs` (`OpticalGlass`, `Brushed`, `Grooves`), `crates/fh6-kit/src/optics.rs` (`Profile::magnifier`, `multilayer`), `crates/fh6-kit/src/shaders/shape.wgsl` (`sd_basic`, `glass_field`), `assets/fonts/saira-condensed/SairaCondensed-ExtraBold.ttf` (glyph sizes), `tools/asset-forge/src/hero/` (`mat.rs`, `part.rs`, `geom.rs`), and the sibling notes' §0 in `shibuya_chromatic_prisma/`, `sapphire_mystery/` and `dichroic_louvre/`.

**Patents and references**
- US 3,055,282, Iris diaphragm (Agfa, 1962): https://patents.google.com/patent/US3055282A/en
- Wikipedia, Diaphragm (optics): https://en.wikipedia.org/wiki/Diaphragm_(optics)
- Wikipedia, Entrance pupil: https://en.wikipedia.org/wiki/Entrance_pupil
- Wikipedia, Shutter (photography): https://en.wikipedia.org/wiki/Shutter_(photography)
- Photos: the Wikimedia Commons pages in §2.

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `docs/specs/optics.md` (§4 contact magnifier, §7 studio and light, §9 coating), `docs/design/families/modern-digital.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`, shift_rpm), `data/design_tokens.json` (`motion.springs`), PR #18 `tools/asset-forge/src/prebuild/kits.rs` and `assets/clusters/aperture_nine/prebuild/manifest.json`, sibling notes in `vernier_loupe/` and `sapphire_mystery/`.
