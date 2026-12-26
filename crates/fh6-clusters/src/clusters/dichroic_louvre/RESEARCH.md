# DichroicLouvre: research note

Build #44, catalog row 32, category Liquid Glass, Target `concept`, family Liquid Glass, view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on 2026-11-28 from the linked source. **Computed** means worked out here with `python3 -I` and numpy (a transfer-matrix code written for this note, checked against the closed forms below, and the kit's own colour pipeline: the Wyman, Sloan and Shirley colour matching fit, 380 to 780 nm in 5 nm steps, balanced to display white, as `fh6_kit::optics::spectrum_to_linear_srgb` does); the inputs and the numbers are given so step 1 can re-run them. **Our reading** is a conclusion or proposal for this dash, open to the board and the direction check. "Unconfirmed" marks what step 1 must still check. Hues are HSV hues of the encoded sRGB colour, normalised to its brightest channel.

## 0. Step 1 completed ahead (orch-liquid-glass, 2026-12-01)

Step 1 (CLUSTER_PROMPT) was run ahead of the build thread on 2026-12-01. **Cited** below means read on 2026-12-01. **Computed** here means re-run on 2026-12-01 with a separate transfer-matrix program written in Rust (scratch, not in the repo): its own complex characteristic matrices with tilted admittances for s and p, T taken from the matrix, and the same Wyman, Sloan and Shirley colour fit (380 to 780 nm, 5 nm steps, balanced so a flat spectrum is (1, 1, 1)). Luminance is CIE Y, which counts out-of-gamut (negative) channels; such colours clip on screen.

### 0.1 What was checked, and what changed

**The maths holds. The colour is a real thin-film equation, not a gradient.**
- **Cited.** The quarter-wave stack formula R = ((n0 n2^(2N) − ns n1^(2N)) / (n0 n2^(2N) + ns n1^(2N)))², which the page calls "approximately" right, and Δf0/f0 = (4/π) arcsin((n2 − n1)/(n2 + n1)) are on the [Distributed Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector) page, citing Sheppard 1995 (Pure and Applied Optics) and Orfanidis 2016. The page does not say which index sits next to the incident medium. The catalog's form, with n_H next to air, is the one that gives Y = (n_H/n_L)^(2N) n_s.
- **Cited.** Edmund Optics equation (1), read on the page: λ_θ = λ_0 √(1 − (n_0 n_i⁻¹ sin θ)²), with n_i the effective index. The page also says the profile distorts and side bands may appear at large angles, and that AOI is usually specified as 0° ± 5° ([Edmund Optics](https://www.edmundoptics.com/knowledge-center/application-notes/optics/optical-filter-orientation/); WebFetch got a 403, so it was read with curl).
- **Cited.** The [Dielectric mirror](https://en.wikipedia.org/wiki/Dielectric_mirror) page gives the band centre as a mean of two cosines, ≈ 1 − sin²θ / n². To first order this is Edmund's square root with n_eff = √(2 / (n_H⁻² + n_L⁻²)).
- **Cited.** The characteristic-matrix method: [Transfer-matrix method](https://en.wikipedia.org/wiki/Transfer-matrix_method_(optics)) (Born and Wolf; Heavens; Mackay and Lakhtakia) and S. J. Byrnes, "Multilayer optical calculations", [arXiv:1603.02720](https://arxiv.org/abs/1603.02720), which covers oblique incidence. Macleod (optics.md [S37]) is the textbook form the kit follows.
- **Cited.** "The total light that hits the dichroic layer equals the wavelengths reflected plus the wavelengths passing through" ([Dichroic glass](https://en.wikipedia.org/wiki/Dichroic_glass)). The same page names the Lycurgus Cup as colloidal silver and gold.
- **Computed, all matching the note.** The closed form and the matrix agree for N = 1 to 10 (0.353997 … 0.998704 … 0.999807). R + T = 1 holds to 6e-15 over 380 to 780 nm, 0 to 85° and both polarisations. n_eff is 1.7538 (√(n_H n_L) is 1.8523). The first-order band centres are 550.0, 547.3, 539.5, 527.2, 503.0 and 477.2 nm at 0, 10, 20, 30, 45 and 60°, against 503.3 and 478.3 from the square root. The 45° s band is 418.5 to 630.8 nm and the p band 436.4 to 593.8 nm. The 8-pair 50% points are 466.9 and 669.1 nm. Every face-on third-order colour in the §4.3 table re-ran to within two counts per channel, with the same luminance. The angle walk and the complement sum (1.000015, 1.000054, 1.000016) also re-ran.
- **Computed.** The ribbon spring (T 0.070 s, ζ 0.90) settles to 2% in 52.3 ms with 0.152% overshoot. The arc length is 1333.9 px with a 49.4 px step. The projected widths and the 221.4 rpm step all check.
- **The kit already has it.** `fh6_kit::optics::multilayer`, `Layer`, `quarter_wave_stack(high, low, pairs, design_nm, order)`, `multilayer_colours`, `stack_effective_index` and `angle_shifted_wavelength` are in the kit (commit f20d1e56). optics.md §9 "Multilayer stacks" and five tests cover them. The §8 LIBRARY GAP for the stack is closed.

**Corrected in place (each marked "corrected 2026-12-01"):**
1. The third-order 50% band is **519.2 to 584.7 nm** (main band). 510.5 and 596.0 nm are where the first side lobes cross one half; the lobes peak at 0.507 at 511.2 and 595.2 nm. The test line in §4.7 is fixed. optics.md §9 already had this right.
2. **The real fins are horizontal blades.** The note had them vertical. From the street the field reads as short bright dashes with long cast streaks, not as a grid of hairlines (B1, §1).
3. "a bandwidth of about 200 nm for 630 nm light" is not on today's Dielectric mirror page. The 202 nm width stands as Computed. The first-order transmitted violet is `#4800FF` with CIE Y **0.021**, so it is very dim.
4. **The end fins still overlap on a 180° arc** (§9 item 1). Computed with face-on 18 × 96 rectangles:
   - On the 200° arc, 2 pairs overlap by up to 10.7 px.
   - On a 180° arc, 2 pairs still overlap, by up to 4.3 px.
   - Radial fins on the 200° arc clear by only 0.9 px.
   - On a **160° arc** (parameter 10 to 170°, step 44.1 px), vertical fins clear by at least 8.5 px. This is the arc to use if the board keeps the catalog arch; 0.6 proposes louvre towers instead.
5. Telemetry status:
   - Tyre slip angle, tyre temperature, slip ratio and combined slip, `yaw`, `puddle`, `rumble_strip` and suspension travel are **decoded from the documented field order, but their offsets are not confirmed**. The 20 golden packets hold 0 in them, and `telemetry.rs` says they wait on real-game check C. The note had them as "offset confirmed at check C".
   - The heading field is `yaw` in the raw packet (`FrameInput::telemetry`), not `orientation`.
   - The body-slip fallback should use `Signals::slip_deg`, which comes from velocity, a field the golden packets do cover.
6. The DBR_SEM file page names no materials, so "Ta2O5 and SiO2" was not confirmed.
7. The note says ArchDaily shows Carpenter's 10 m dichroic louvre window. ArchDaily's gallery has no photograph of it (its 1985 to 1987 entry is "Structural Glass Prisms"). It does have a darker, low-sun photograph of the benchmark, now fetched (16).

**A new finding that changes the design (board decision; our reading).** On OLED black the recommended look is a backlit face showing the transmitted colour T(θ), plus the reflected colour R(θ) as the glint (§4.4). With that look, a **third-order** stack gives **pastel faces**: the transmitted saturation is 0.38 to 0.66 at λ0 450 to 570 and 640 nm (§4.3 table), because white minus a narrow band is pale. A **first-order** stack is the other way round: its reflection is pale, but **its transmitted colours are fully saturated stage-filter colours**. Computed, face-on, first order, 8 pairs, transmitted (CIE Y):

| λ0 | 400 | 430 | 450 | 480 | 510 | 550 | 600 | 650 | 700 |
|---|---|---|---|---|---|---|---|---|---|
| T | `#FFF400` yellow 0.74 | `#FFC500` amber 0.62 | `#FF9C00` orange 0.47 | `#FF5200` red-orange 0.24 | `#FF00AF` magenta 0.08 | `#4800FF` violet 0.02 | `#0053FF` blue 0.09 | `#00BEFF` sky 0.34 | `#00EEFF` cyan 0.62 |

The real references read like this: Chris Wood's casts (12) and the stage colour wheel are saturated yellow, orange, magenta, blue and cyan, in reflection on black (05) and in transmission (06), each the complement of the other. So the board should pick per palette:
- **First order, transmitted side** for amber, orange, magenta, blue and cyan primaries. Avoid violet (λ0 520 to 590), which is too dim.
- **Third order, reflected side** for green primaries. A single stop band cannot transmit green; the wheel's green transmitting segment (06) needs a two-band design, which is out of scope.

`quarter_wave_stack(.., order)` covers both, and the complement flip (§7.1) works either way. Note the cost: a first-order stack's complement-flip wall is pale and bright (Y up to 0.98 before the 45% cap), so the flip must stay under the gear's brightness.

### 0.2 What stays open

- **Telemetry (97% rule).** The offsets and units of the per-tyre slip angle, tyre temperature (the page states no unit), slip ratio, combined slip and `yaw` wait on real-game check C. So does the slip angle's unit (radians or normalised; not stated). Only the race flag, the timestamp, the three rpm fields (current, idle 900, max 8000 in packet 01), acceleration, velocity, car ordinal, drivetrain, speed, power, boost, throttle, brake, gear and steer are covered by `tests/golden/packets`; the tyre fields are absent from the golden JSON. The tyre fins must have a fallback that works with these fields at 0 (MODEL body slip from `slip_deg`, rims off).
- **Board decisions:**
  - the stack order and side (0.1)
  - the skeleton: the two louvre towers (0.6, proposed after the coordinator's sibling note), or the catalog arch at 160°. If the arch is kept, the clash with LumenEtch, FibreOpticCorona and ApertureNine stands.
  - whether the glint really moves between the towers with lateral G: the key light's geometry on horizontal-axis slats has to be checked on the board
  - the complement flip against the brief's shift-colour step (§7)
  - the throttle 70 to 100% mapping under the 45% cap
- **Licences.** The Sundberg photographs (Architect), the JCDA photograph (ArchDaily), the Colossal photographs and the Eliasson photograph are all-rights-reserved press images. They are kept for reference only and are never shipped or traced.
- **Order rule 14 (Penpot → ComfyUI → Blender).** The brief says "procedural only", and nothing is pre-built. Our reading: the dash reuses the `liquid_glass` studio (a Blender render with its ComfyUI panorama). An optional Blender fin turntable (§8, third gap) is the only bespoke asset. The build thread decides and says so in its handover.
- **Optional LIBRARY GAP.** The 256 × 34 dichroic review table (§8, second gap) is still not built. It is only needed for the board and reviewers.

### 0.3 Photos fetched

16 images in `D:\FH6\dashes\dichroic_louvre\references\`, listed with sources, licences, sizes and contents in `SOURCES.md` beside them. Every one was opened and checked against the note.
- Benchmark: 01 to 03 (the Sundberg photographs in Architect, about 1920 to 1980 px wide) and 16 (JCDA via ArchDaily, 1800 × 1198, a low-sun view with yellow and violet streaks side by side on a darker ground; a better match for OLED black than the daylight views).
- Physics: 04 and 05 (colour wheel; 05 shows saturated reflected panes on black with thin iridescent cut edges), 06, 07 (the tilt animation), 08 (filters casting complementary coloured light), 09 and 10.
- Art: 11 to 13 (Chris Wood; 12 shows clear panes with 1 px bright glass edges and saturated cast colour) and 14 (Harpa, a few colour-effect panes among clear ones).
- Counter-example: 15 (the Lycurgus Cup).

What the photos add:
- The fins' cut edges read as thin bright glass lines, even where the face is pale. This supports the 1 px uncoated rim (Wood 12, wheel 05).
- At low sun, the cast streaks carry more colour than the fins themselves (16). This supports idea 2a of §5 as a strong, but still capped, element.

### 0.4 5-golden benchmark inspection (DESIGN_BAR §1)

| Golden (`tests/golden/images/`) | Take | Do not copy |
|---|---|---|
| `LiquidGlass_02_mid_cruise.png` | Dark-field reading: glass shows only where its rims mirror the studio, and a black core keeps the gear white. One G-driven light moves every highlight together. The gear is the brightest thing on the dash. | Its skeleton: a rod across the crown with a pill strip, speed and info capsules either side of a round gear lens, and the G lens underneath. This dash has no capsules and no rod. |
| `PorscheAnalog_02_mid_cruise.png` | Only the discipline of one hub and one hero: everything else steps down in brightness. | Its look. TJX called the merged PorscheAnalog "amateur hour" (2026-12-01). Also no bezels, dial faces, needles or numbered scales: the fins are the scale. |
| `BoschDdu_02_mid_cruise.png` | A strict grid, tabular digits that never jitter, and a shift strip that stays dark until it means something. | The housing, the tiles, the panel labels and the blue arc around the rpm digits. This dash has no box. |
| `Gt7HoodPro_hood_02_mid_cruise.png` | Frameless type on black with a thin keyline, the dark-until-alert strip, and a compact tyre footprint for rank 4. | The hood layout and the long bar plinth. This dash is cockpit only. |
| `RetroCyber_02_mid_cruise.png` | A segmented rpm display where each element's state is readable alone, which is what the fins are. | The VFD cavity, the phosphor glow, the 7-segment ghosts and the cyan-to-red stepped colours. The fin colour comes from the stack, not from steps. |

### 0.5 Kit & Prebuild Reuse Gate (pre-Penpot)

- `KPR1`: yes. There is no `assets/clusters/dichroic_louvre/` folder and no `prebuild/manifest.json`. PREBUILD.md (line 25) and `tools/asset-forge/src/prebuild/kits.rs` list DichroicLouvre as "procedural only". `recipes/dichroic_louvre.rs` says "none yet".
- `KPR2`: yes. Kit mapping:
  - stack colours: `optics::{multilayer, quarter_wave_stack, multilayer_colours, stack_effective_index, angle_shifted_wavelength}`
  - colour: `spectrum_to_linear_srgb`, `cie_xyz`
  - uncoated edge rim: `fresnel_dielectric`; or `OpticalGlass` with `Environment` set to the shared studio
  - fins as oriented quads: `Painter::rotate_about` plus `Shape::Rect`/`RoundRect`, or `Shape::Polygon`
  - glow: `Painter::glow` and `Bloom` (fin edges only, per the brief)
  - the fin spring with feed-forward: `anim::{Spring, SpringSpec}` with `update_tracking`
  - readout digits and the shift-state hysteresis: `Hysteresis`
  - the strip strobe: `StrobeClock`/`Strobe`
  - the dimming pad: `Pool` (or common's `dimming_pad`)
  - the logo: `logo::CarLogo`
  - no fluid, particles, mesh or scrim is needed.
- `KPR3`: yes. From `common/`:
  - `ShiftLights` / `shift::{PodStyle, draw_pod, LimiterCue}` for the 15-pod strip
  - `HeroGear` / `GearGlyph` for the gear
  - `speed::TabularSpeed` / `SpeedReadout` for the speed
  - `VirtualLight` for the G-swung light azimuth, which sets the glint
  - `glass_plate::{dimming_pad, legibility_halo}`
  - `tyre_slip::{TyreSlipQuad, TyreStep, Corner}` for the slip and temperature steps and outlines; the fin drawing is the dash's own
  - `label::{micro_label, logo_zone}`
  - `review.rs` for the states and the sequence; `housing.rs` with no housing
- `KPR4`: NOT ASSESSED (no recipe yet). The plan reuses `assets/clusters/liquid_glass/studio_env.png` (seed 77301; its plate seed 77203), which the pilot vetted and shipped. The optional fin turntable goes through `hero/` (`Part::extrude`, the `sapphire`/glass material in `mat.rs`, `rig.rs`), never through hand-written bpy. The `kinetic_liquid_metal` thin-film LUTs (`oil_on_*_film.png`) are a single film on metal. They are **not** reusable for a dielectric stack.
- `KPR5`: yes. There is no departure. If the board wants curved or domed fins, the shared kit addition would be a route (d) coated-glass paint: `OpticalGlass` with a baked coating table that replaces F_c by R_c(cos θ) and 1 − F_c by T_c(cos θ). It would get a CPU reference and a test, and the coordinator would schedule it. Flat fins do not need it: under the orthographic 2.5D view, every pixel of a flat face sees the same angle, so a fin's face colour is one closed-form value per frame (route (a)).
- `KPR8` / `KPR9`: NOT ASSESSED. There is no prebuilt or SDXL texture for this dash.
- Findings:
  - At load, the dash bakes 256 cos θ entries × 81 wavelengths of a 16-layer stack, about 40 ms in release (optics.md §9). A palette change re-bakes, so the bake must reuse its buffer (no allocation after warm-up) and either run in steps over a few frames or accept one hitch on a rare event.
  - Per frame the dash only reads 28 LUT entries.

### 0.6 Sibling check (CATALOG "Tell it apart")

**Finding: the catalog arch shares one skeleton with three siblings.** DichroicLouvre, `FibreOpticCorona` and `LumenEtch` all use this layout:
- an arch of rpm-ordered elements round the gear (200 to 210°, about 1100 to 1200 px wide)
- a pod or dot strip about 40 px tall above the apex
- the speed on the left of the gear, in Saira 300 with ghost 8s
- the rank-4 tyre or faceplate figure under the gear

Only the hero object differs: turning fins, fibres lit along their length, and etched lines lit from an edge. At thumbnail size the three can be mistaken for each other.

The other siblings are clear of it:
- `LiquidGlass` has a straight rod and capsules.
- `VernierLoupe` has a straight rail with a gliding loupe.
- `ShibuyaChromaticPrisma` has a prism and a beam fan.
- `SapphireMystery` has a floating hand in an invisible disc.
- `ApertureNine` has a closed iris.
- `VisionSpatialGlass` has a triptych of panes at four depths.
- `VisionPetals` has a flower of petals.

`ApertureNine` is the fourth dash on the same theme: an iris ring round a centred gear. The coordinator flagged this on 2026-12-01 from the ShibuyaChromaticPrisma research: CATALOG "Tell it apart" forbids four dashes sharing one skeleton. So the arch is dropped.

**Proposed skeleton: two louvre towers (Our reading).** This follows the physics and the benchmark. Carpenter's fins are horizontal blades (photos 01 to 03 and 16), and a louvre or Venetian blind is a stack of horizontal slats that turn about their long axes.

- **Rank 3, the towers.** Two vertical banks of horizontal slats stand at the left and right edges of the envelope, 14 slats each (the catalog's 28).
  - Each slat is 220 × 18 face-on and 1 px thick, on a 26 px pitch.
  - Each turns about its horizontal long axis. Edge-on it is a 1 px horizontal hairline, so the tower reads as a ruled column. Face-on it is a lit dichroic pane, so the tower reads as a closed blind of coloured glass.
  - The rpm closes the slats from the bottom up, so the tower fills like a level. Both towers move together (mirrored).
  - Turning about a horizontal axis tilts each slat towards or away from the eye. Its viewing angle is therefore exactly its turn angle, and the angle walk of §4.3 shows up along the turning front.
- **Rank 1, 2, 4 and 5 sit in the row between the towers:** the gear centred, the speed on its left, the logo on its right, the 15-pod strip above the gear between the tower tops, and the tyre fins under the gear.
- **The light.** The G-swung key light moves the reflected glint from one tower towards the other in a corner (to be checked on the board against the studio's key at azimuth −135°).

What makes it different:
- **From LumenEtch, FibreOpticCorona and ApertureNine:** there is no arc, ring or iris round the gear. The rpm is two straight vertical columns at the envelope's edges, filling bottom-up. The gear stands in an open row, not at the centre of a figure.
- **From SapphireMystery** (an empty round dial at X 1920, with the gear under a centre cabochon): nothing is round and nothing is centred except the gear glyph. It has no dial, no hand and no cabochon.
- **From VernierLoupe** (a straight rail with a loupe across the crown): the rpm elements are vertical columns at the sides, not a horizontal rail at the top, and nothing glides.
- **From `LiquidGlass`** (a rod and capsules) and **from `VisionSpatialGlass`** (two horizontal wing panes toed in behind a front pane, with a ribbon running across them): the towers are stacks of discrete slats that change height (1 px to 18 px). They have no pane, no ribbon and no homography.
- **What only this dash shows:** two complementary colours at once (the transmitted face and the reflected glint), the whole-tower complement flip at the shift point, and cast streaks of the transmitted colour (§5 idea 2a, photo 16).

At thumbnail size its signature is two ruled columns that turn into coloured blinds.

If the board keeps the catalog arch instead, use the 160° arc of 0.1. The sibling clash then stands and goes back to the coordinator.

### 0.7 Board brief (Penpot)

Units are 4K px relative to the cockpit anchor (1920, 1835); x points right and y points down. The envelope is **1440 × 560** at x −720..720, y −320..240 (tokens `layout.cockpit.envelope`; CLUSTER_PROMPT step 2). The brief's 1440 × 420 is superseded by the tokens. The view is cockpit only.

The skeleton is the two louvre towers of 0.6 (Our reading). The ranks are the brief's.

| Rank | Zone | Size and place |
|---|---|---|
| 1 | Gear | Saira Condensed 700, cap 200, centred at G = (0, −10); the cap spans y −110..+90. Dimming pad radius 140 at G, alpha up to 140 × (1 − scrim), held at ≥ 7:1. |
| 1 | Shift strip | 15 pods, 760 × 40, centre (0, −290), so y −310..−270, between the tower tops (x ±380 against the towers' inner edge at ±480). This is under the 42 px strobe limit and over the 720 px row minimum. |
| 2 | Speed | Saira 300, cap 104, tabular, ghost 8s, centre (−300, −10), about 200 px wide, so x −400..−200. Unit label in Titillium Web 600 caps, 22 px, at (−300, +70). It sits 300 px from the gear (the limit is 460) and 80 px clear of the left tower. |
| 3 | Louvre towers | Two towers at x −700..−480 and +480..+700, each 14 horizontal slats, 220 × 18 face-on and 1 px thick, on a 26 px pitch. Slat centres run y −249..+89, so the towers span y −258..+98. Each slat turns about its long horizontal axis; projected height is 18 |cos θ| + |sin θ| (18.0, 16.1, 9.9, 4.1 and 1.0 px at 0, 30, 60, 80 and 90°), so a slat never leaves its 26 px pitch and slats never overlap. The rpm closes slats bottom to top, both towers mirrored: a 442.9 rpm step on an 800 to 7,000 car, with a band of 2 steps. Option: 28 staggered thresholds (left on even, right on odd, a 221.4 rpm step), which echoes the benchmark's staggered grid. |
| 4 | Tyre fins | A car footprint in a 240 × 120 zone at (0, +170), y +110..+230, directly under the gear (the board checks rule 4's "under speed and gear"). Four 14 × 52 fins at (±60, +140) and (±60, +200), yawing up to ±30°. |
| 5 | Labels and logo | Titillium Web 600 caps, ≥ 22 px, at ≤ 20% luminance. Logo zone mirrors the speed at (+300, −10): a 220 × 44 wordmark or a crest ≤ 96, so x +190..+410, clear of the right tower. It shows brand, name or both (`label::logo_zone`). |

All of it fits inside x ±700, y −310..+230. The envelope is x ±720, y −320..+240.

States to draw:
1. **Idle (800 rpm).** All 28 slats edge-on as 1 px uncoated rims mirroring the studio: two ruled columns. The strip is dark, the gear shows N, the speed shows 0. Nothing moves.
2. **Mid cruise (about 4,000 rpm on an 800 to 7,000 car).** The bottom 7 slats of each tower are face-on, showing T(0) at no more than 45% intensity (throttle 70 to 100% of that). The next 1 or 2 slats are in the turning band and show the angle walk. Slats between 22° and 45° show the R(θ) glint at light azimuth 135°. Faint transmitted-colour casts sit at ≤ 8%.
3. **Redline strobe.** All 28 slats are face-on: two closed blinds. The complement flip shows R(0) steadily over both towers, under the gear's brightness. The strip is on its lit strobe frame. The gear keeps its colour.
4. **Drift braking.** The rpm is falling, so about 5 slats per tower are face-on and the rest have rolled back open from the top. The light azimuth is swung 25° at 1.5 g, so the glint has moved towards one tower. The tyre fins are yawed by slip (MODEL fallback while the offsets are open). The front caution rims are lit with brake above 0.6, with amber and red slip rims that also change width.

**The glass rule applied:**
- Each fin is clear glass, n 1.52, carrying the stack. There is no frost, no flat tint, no painted rim and no fresnel band.
- A face's colour is the light under the glass filtered by the stack's T(θ) at that fin's current angle, plus the studio mirrored with R(θ). Both are computed each frame from the bake, never a fixed fill.
- The edge is the uncoated Fresnel rim.
- The brief's "accent fresnel sheen" is replaced by the real R(θ) glint.
- Colour comes only from the light under the glass and the catalog's interference row.

### 0.8 What the build thread can skip

- **Re-deriving or re-checking the stack maths.** Every number in §4 was re-run independently today, the two errors are fixed, and the kit already implements and tests it (`optics::multilayer` and the four helpers beside it).
- **Building the multilayer kit feature.** It is closed.
- **Fetching reference photos and hunting a second benchmark.** 16 photos are in `D:\FH6\dashes\dichroic_louvre\references\` with `SOURCES.md`. ArchDaily has no photo of the louvre window, and the low-sun photo 16 is the best dark-ground view found.
- **The 5-golden inspection, the pre-Penpot reuse gate (KPR1 to KPR3, KPR5) and the sibling check.** Act on 0.6, but do not redo the work.
- **Fin geometry.** For the towers: the slat sizes, the 26 px pitch, the clearances, the projected height and the rpm steps (442.9 rpm mirrored, or 221.4 rpm staggered). For the catalog arch: the 160° arc, the 44.1 px step and the overlaps. Both are computed, and the band of 2 steps and the spring numbers are checked.
- **Pre-build and ComfyUI texture work for the fins.** There are none; reuse the `liquid_glass` studio.
- **Still to do:** the Penpot board (from 0.7), the board decisions in 0.2, the build, the goldens and the reviews.

## 1. The real display or benchmark

**The benchmark: James Carpenter Design Associates, "Dichroic Light Field", Millennium Tower, Columbus Avenue, New York (1994 to 1995).** JCDA covered the building's block-long blind masonry wall with a glass screen, and "from this screen projects a matrix of 2-foot-long dichroic glass fins" that pick up sun, overcast sky, nearby buildings and electric light at night; the look changes as the viewer moves (**Cited**, [Architect, "Bending Light", 2017](https://www.architectmagazine.com/technology/lighting/bending-light_o/), with three photographs by David Sundberg). A second description: a flat plane of semi-reflective glass panels with dichroic fins standing perpendicular to it; passers-by see different colours by their angle of approach, and on a sunny winter day it shows "cross-hatched reflections, transmissions and cast shadows" (**Cited**, [ArchDaily, Light Matters: James Carpenter, 2013](https://www.archdaily.com/454892/light-matters-glass-beyond-transparency-with-james-carpenter)).

Why this one. It is the real object closest to the brief: a regular array of thin dichroic fins standing out of a dark plane, read by the angle between fin, light and eye. Nothing has to be invented to explain it. The real fins are horizontal blades, not vertical ones (seen on the three Sundberg photographs and the JCDA low-sun photograph; corrected 2026-12-01). The dash's vertical fins on an arch are this dash's own.

What makes it recognisable (step 1 confirms each point on the Sundberg photographs):

| # | Feature | Label |
|---|---|---|
| B1 | A regular matrix of identical thin fins, all parallel, standing out of a plane. From the street the field reads as a staggered grid of short bright dashes; close up each fin is a pale bar with a thin coloured edge, and beside it lies a long bright streak of cast light. (corrected 2026-12-01: the photos show short bars and streaks, not "thin lines, not panels".) | **Cited** (matrix, perpendicular fins); the look is our reading of photos 01 to 03 and 16 in `D:\FH6\dashes\dichroic_louvre\references\` |
| B2 | Two colours per pane: the transmitted light takes one colour and the reflected light the colour of "the remaining spectrum". | **Cited**, ArchDaily on Carpenter's dichroic window; [Wikipedia, Dichroic glass](https://en.wikipedia.org/wiki/Dichroic_glass) ("total light ... equals the wavelengths reflected plus the wavelengths passing through") |
| B3 | The colour moves with the angle of light or view, towards the blue as the angle grows. | **Cited**, ArchDaily; [Wikipedia, Dielectric mirror](https://en.wikipedia.org/wiki/Dielectric_mirror) |
| B4 | Coloured light and shadows thrown onto the surfaces round the fins. | **Cited**, ArchDaily; Architect (Folded Light "casts differing complementary colors on either side") |
| B5 | It is dark-field: what lights a fin is the sky, a building or a lamp it mirrors or that shines through it. Against a dark background a fin that mirrors nothing is invisible. | Our reading; the family's dark-field rule (`docs/design/families/liquid-glass.md`) |

**Supporting references (not the benchmark).**
- **Chris Wood**, dichroic glass installations: for the Cle de Peau Beaute commission "40 spirals, each with 40 dichroic elements", which "project 40 millimeters from the surface", outer circle 1,600 mm (**Cited**, [Colossal, 2022](https://www.thisiscolossal.com/2022/06/chris-wood-dichroic-glass-installation/)); her works use panels of dichroic glass and throw patterns onto nearby surfaces (**Cited**, [Colossal, 2017](https://www.thisiscolossal.com/2017/02/new-geometric-dichroic-glass-installations-by-chris-wood/)). Small fins standing out of a plane, each tilted to its neighbour, is the brief's arch at tabletop scale.
- **Olafur Eliasson**: the Harpa facades (with Henning Larsen Architects, 2005 to 2011) put "panes of colour-effect filter glass" in the quasi-brick modules, which "appear to be different colours according to how the light hits them" (**Cited**, [Studio Olafur Eliasson, Harpa facades](https://olafureliasson.net/artwork/facades-of-harpa-reykjavik-concert-hall-and-conference-centre-2005-2011/)); "Colour square sphere" (2007) uses "colour-effect filter glass" and casts "multiple fragmented coloured reflections" onto the room (**Cited**, [olafureliasson.net](https://olafureliasson.net/artwork/colour-square-sphere-2007/)).
- **Flip-disc displays** as a rotating-element readout: a disc on an axle with a magnet, flipped by a pulse of about 0.5 A for about 1 ms, holding its state without power; one at a time a driver flips about 1,000 discs a second (**Cited**, [Hackster, M. Saj, 2023](https://www.hackster.io/MarcinSaj/flip-disc-display-how-it-works-and-how-it-is-built-057045)). "Rotation stops when the disc hits the post" and a row-by-row drive takes a few seconds, with a distinctive sound (**Cited**, [Wikipedia, Flip-disc display](https://en.wikipedia.org/wiki/Flip-disc_display)).
- **Apple Liquid Glass** (WWDC25) for the travelling highlight: see `crates/fh6-clusters/src/clusters/liquid_glass/RESEARCH.md`; not re-read here.
- **Counter-example:** the Lycurgus Cup is "dichroic" by colloidal gold and silver, not thin films (**Cited**, Wikipedia, Dichroic glass), so it has no angle shift. The dash must not borrow its look.

**A better target?** None found. Carpenter's 1987 window with dichroic glass louvres (about 10 m high, "upward slanting bars of light", ArchDaily) is the same idea indoors; no photograph was opened. Unconfirmed: step 1 can look for it as a second benchmark. (Checked 2026-12-01: ArchDaily's gallery has no photograph of that window; its 1985 to 1987 entry is "Structural Glass Prisms", Christian Theological Seminary. It does have a better photograph of the benchmark itself, a low-sun view on a darker ground with yellow and violet streaks side by side; fetched as `16_dlf_low_sun_streaks_jcda.jpg`.)

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Benchmark: Dichroic Light Field facade, fins projecting from the glass screen (Sundberg) | page figure 4 ("Dichroic Light Field, New York, (1994-95)") | [Architect, Bending Light](https://www.architectmagazine.com/technology/lighting/bending-light_o/) |
| 2 | Benchmark: colour and shadow variations on the same work | page figure 5 | same |
| 3 | Benchmark: close-up of the dichroic fins | page figure 6 | same |
| 4 | One dichroic colour wheel photographed in reflected and in transmitted white light (the complementary pair) | https://upload.wikimedia.org/wikipedia/commons/3/38/Dichroic_color_wheel_reflection_vs_transmission_CC-BY-SA_4.0.webp | [file page](https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_reflection_vs_transmission_CC-BY-SA_4.0.webp) |
| 5 | The same wheel in reflection on a dark ground (how a coated pane reads on OLED black) | https://upload.wikimedia.org/wikipedia/commons/2/22/Dichroic_color_wheel_75mm_reflection_dark_background_PC221874.webp | [file page](https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_75mm_reflection_dark_background_PC221874.webp) |
| 6 | The same wheel in transmission | https://upload.wikimedia.org/wikipedia/commons/e/e3/Dichroic_color_wheel_75mm_transmission_PC221862.webp | [file page](https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_75mm_transmission_PC221862.webp) |
| 7 | Animation: three dielectric filters tilted, the transmitted colour shifting with angle | https://upload.wikimedia.org/wikipedia/commons/2/26/Dielectric_filter_tilted.gif | [file page](https://commons.wikimedia.org/wiki/File:Dielectric_filter_tilted.gif) |
| 8 | Dichroic filters (public domain) | https://upload.wikimedia.org/wikipedia/commons/4/49/Dichroic_filters.jpg | [file page](https://commons.wikimedia.org/wiki/File:Dichroic_filters.jpg) |
| 9 | Laboratory dichroic mirror | https://upload.wikimedia.org/wikipedia/commons/9/96/Dichroicmirror.JPG | [file page](https://commons.wikimedia.org/wiki/File:Dichroicmirror.JPG) |
| 10 | Electron micrograph of a tiny dielectric mirror cut from a larger piece (the file page names no materials; "Ta2O5 and SiO2" was not confirmed, corrected 2026-12-01) | https://upload.wikimedia.org/wikipedia/commons/1/1c/DBR_SEM.jpg | [file page](https://commons.wikimedia.org/wiki/File:DBR_SEM.jpg) |
| 11 | Chris Wood, Cle de Peau Beaute commission (spirals of dichroic elements) | https://www.thisiscolossal.com/wp-content/uploads/2022/06/wood-2.jpg | [Colossal 2022](https://www.thisiscolossal.com/2022/06/chris-wood-dichroic-glass-installation/) |
| 12 | Chris Wood, detail of the same commission | https://www.thisiscolossal.com/wp-content/uploads/2022/06/wood-1.jpg | same |
| 13 | Chris Wood, "Murmuration" (2019) | https://www.thisiscolossal.com/wp-content/uploads/2022/06/wood-9.jpg | same |
| 14 | Harpa facades, colour-effect filter glass in the quasi bricks | page figures (Nic Lehoux, 2013) | [Studio Olafur Eliasson](https://olafureliasson.net/artwork/facades-of-harpa-reykjavik-concert-hall-and-conference-centre-2005-2011/) |
| 15 | Counter-example: Lycurgus Cup lit from behind (colloidal, no angle shift) | https://upload.wikimedia.org/wikipedia/commons/3/31/Lycurgus_Cup_red_BM_MME1958.12-2.1.jpg | [Wikipedia, Dichroic glass](https://en.wikipedia.org/wiki/Dichroic_glass) |

The Commons URLs came from the Commons API (imageinfo). The Colossal URLs came from the article body. None was downloaded here; the PC fetches them. (Fetched 2026-12-01 into `D:\FH6\dashes\dichroic_louvre\references\` with `SOURCES.md`; see section 0.) Drive `references` folder (holds `SOURCES.md`): https://drive.google.com/drive/folders/1xlOlrt0TYI6QcpWXcj95Ob3O4BrY3pFK

## 3. How the real thing behaves, with motion notes

The benchmark is a static artwork: its fins never move. Only the light and the viewer move, and the colour responds at once. The kinetic part comes from louvres and flip-discs, which turn on their own axes and stop against a post (section 1). Our reading for each state of the dash:

| State | What moves | What stays still |
|---|---|---|
| Start-up | Show over 200 ms by growing the glass (family rule), never opacity. Gear and speed are live from frame 1. An optional ignition sweep (tokens: 350 ms up, 300 ms down, first `IsRaceOn` only) turns the fins face-on and back, left to right, with the rpm sweep and nothing added. | The arch geometry. |
| Idle | All fins edge-on except those below idle rpm (none): 28 hairlines. Nothing moves at constant telemetry. | Everything. |
| Cruise | Fins below the current rpm are face-on, one or two fins in the band are partly turned and show the in-between colour (section 4.3). Light azimuth sits at 135 degrees. | Fins above the rpm stay hairlines. |
| Pull to the limiter | The turning front runs clockwise round the arch at the rate rpm rises; each fin's colour sweeps from the grazing colour to the face-on colour as it turns. | Gear and speed glyphs. |
| Shift point and limiter | The last fin turns face-on at the shift rpm; the arch changes state once, steadily (section 7). Only the 15-pod strip strobes (10 Hz, 50% duty; 2 Hz breath in reduced flash). | The arch: it never flashes. |
| Gear change | The rpm falls, so fins roll back edge-on from the right end. The ribbon spring (T 0.070 s, zeta 0.90) settles to 2% in 52.3 ms with 0.15% overshoot (**Computed**), so the wave is the rpm itself. | The new gear glyph enters on the tokens' gear change. |
| Braking | Brake lights the caution rim of the front tyre fins. The arch follows rpm down. | Arch colour. |
| Drift and lateral G | The light azimuth swings (tokens: 135 + 25 x clamp(gLat / 1.5) degrees on the light spring, T 0.150 s), so the glint moves across the fin faces (section 4.4). Tyre fins yaw with their slip angle. | Fin angles (rpm only). |
| Reverse and neutral | Glyph shows R or N; fins follow rpm as always. | The arch layout. |
| Shut-down and pause | The app hides the dash within one frame. | Nothing animates out. |

## 4. The maths and physics

### 4.1 The catalog row: checked

The catalog's reflectance R = ((n0 nL^(2N) - ns nH^(2N)) / (n0 nL^(2N) + ns nH^(2N)))^2 is the quarter-wave stack with the high index next to the incident medium: air | (H L)^N | substrate. Each quarter-wave layer turns an admittance Y into n^2 / Y, so the stack presents Y = (nH / nL)^(2N) ns and R = ((n0 - Y) / (n0 + Y))^2. **Cited**: the same formula, "approximately", for quarter-wave pairs, [Wikipedia, Distributed Bragg reflector](https://en.wikipedia.org/wiki/Distributed_Bragg_reflector) (citing Sheppard 1995).

**Computed** (n0 1.0, nH 2.35, nL 1.46, ns 1.52, design 550 nm):
- N = 8 gives **R = 0.998704** by the closed form and by the transfer-matrix code, s and p alike at normal incidence. **The catalog value checks.**
- R for N = 1 to 10: 0.353997, 0.674809, 0.859501, 0.943258, 0.977706, 0.991335, 0.996647, 0.998704, 0.999500, 0.999807.
- An odd stack (H L)^8 H, 17 layers, gives 0.999458 (Y = (nH/nL)^16 nH^2 / ns).
- **R + T = 1:** the worst |R + T - 1| over 380 to 780 nm, 0 to 85 degrees and both polarisations is 2.9e-15. The test should compute T from the matrix (4 eta0 eta_s / |eta0 B + C|^2), not as 1 - R, or it proves nothing.

### 4.2 The angle shift: checked, with the effective index found

The blue shift λ_θ = λ0 sqrt(1 - (n0 sin θ / n_eff)^2) is Edmund Optics' equation (1) (**Cited**, [Edmund Optics, Optical Filter Orientation](https://www.edmundoptics.com/knowledge-center/application-notes/optics/optical-filter-orientation/)): "the optical path length within the multilayer coating shortens", and at larger angles the profile distorts and side bands appear. For a quarter-wave mirror Wikipedia gives the centre as λ_θ / λ_0 = (cos θ_H + cos θ_L) / 2 ≈ 1 - sin^2 θ / n^2 to first order, with 1/n^2 the mean of 1/nH^2 and 1/nL^2 (**Cited**, [Dielectric mirror](https://en.wikipedia.org/wiki/Dielectric_mirror); the formula renders badly in page text, so step 1 checks it on the page). (Checked 2026-12-01: the page has the cos-sum form and the first-order ≈ 1 − sin²θ / n²; the expansion of (cos θ_H + cos θ_L)/2 gives 1 − sin²θ (n_H⁻² + n_L⁻²)/4 = 1 − sin²θ / (2 n_eff²), the same first-order term as Edmund's square root with n_eff; Edmund's equation (1) was read on the page as λ_θ = λ_0 √(1 − (n_0 n_i⁻¹ sin θ)²).)

**Computed** for the catalog's stack:
- **n_eff = sqrt(2 / (nH^-2 + nL^-2)) = 1.7538.** Fitting n_eff to the transfer-matrix band centre gives 1.754 at 10 to 30 degrees and 1.745 to 1.750 at 45 to 60 degrees. The tempting sqrt(nH nL) = 1.852 is wrong here: it puts the 45-degree centre 5 nm too red.
- Band centre (mean of the 50% edges in frequency, unpolarised): 550.0, 547.3, 539.5, 527.2, 503.2 and 477.5 nm at 0, 10, 20, 30, 45 and 60 degrees. The sqrt form with n_eff 1.7538 gives 543.98 (15 deg), 527.18, 503.32 and 478.27 nm: within 0.8 nm to 60 degrees. Test: centre(45 deg) = 503.3 nm within 1 nm.
- **Polarisation splits the edges.** At 45 degrees the s band runs 418.5 to 630.8 nm and the p band 436.4 to 593.8 nm: p is 37 nm narrower on the red side. Average s and p (unpolarised light), as `thin_film_reflectance` already does.
- Past about 70 degrees the s band runs off the blue end of the visible and the single n_eff stops describing the shape. Fin angles from 70 to 90 degrees are 3 to 1 px wide anyway (section 4.5).

### 4.3 The colour: the catalog stack is a near-white mirror

The stop band's width is Δf / f0 = (4/π) arcsin((nH - nL) / (nH + nL)) (**Cited**, DBR page): 0.3002 here, edges 478 and 647 nm for the infinite stack (**Computed**); the 8-pair stack's 50% points are 467 and 669 nm. That band covers green, yellow and red, so the reflected colour is **pale yellow `#F5FF9E`, luminance 0.979, saturation 0.38**, and the transmitted colour is saturated violet `#4A00FF` (**Computed**). A first-order stack of TiO2-like and silica-like layers is a broadband mirror, which is what Wikipedia says: "a bandwidth of about 200 nm for 630 nm light". It does not read as a coloured pane. (corrected 2026-12-01: that quote is not on today's Dielectric mirror page; the 202 nm width of this stack's band stands as **Computed**. The transmitted violet re-ran as `#4800FF`, hue 257, CIE luminance Y 0.021 (very dim), within two counts of `#4A00FF`.)

**Recommended: a third-order stack** (each layer 3λ0 / (4n), same materials, 8 pairs). The band narrows by a factor of three (infinite-stack edges 524 and 579 nm, main-band 50% points 519.2 and 584.7 nm at λ0 550, **Computed**; corrected 2026-12-01: 510.5 and 596.0 nm are where the first side lobes, peaking at 0.507 at 511.2 and 595.2 nm, cross one half, as optics.md §9 already says) and the colours saturate. Face-on colours by design wavelength (**Computed**, hue in degrees):

| λ0 nm | Reflected | Hue | Luminance | Transmitted | Hue |
|---|---|---|---|---|---|
| 450 | `#465AFF` | 234 | 0.143 | `#FFFB57` | 58 |
| 480 | `#00BBFF` | 196 | 0.240 | `#FFCF9F` | 30 |
| 510 | `#00FF9E` | 157 | 0.429 | `#FF94D2` | 325 |
| 530 | `#00FF60` | 143 | 0.566 | `#FF72EA` | 309 |
| 550 | `#90FF3B` | 94 | 0.652 | `#E672FF` | 290 |
| 570 | `#FFF935` | 58 | 0.637 | `#949CFF` | 236 |
| 590 | `#FFAB36` | 35 | 0.552 | `#00C8FF` | 193 |
| 610 | `#FF7F3F` | 20 | 0.442 | `#00E6FF` | 186 |
| 640 | `#FF615C` | 2 | 0.275 | `#5DFEFF` | 180 |

Above λ0 640 nm the fifth-order band (3λ0/5) enters the violet, so the reflected colour turns magenta and purple (hues 324 to 258 for λ0 680 to 730, luminance 0.15 to 0.11). Between them the reflected side reaches every hue; the transmitted side covers cyan through blue, violet, magenta and red to yellow (179 to 65) but no green.

Turning one fin (λ0 550, third order), reflected then transmitted: 0 deg `#90FF3B`/`#E672FF`, 15 deg `#66FF3F`/`#F770FF`, 30 deg `#00FF5E`/`#FF77EA`, 45 deg `#00FFB1`/`#FFA5D4`, 60 deg `#52C8FF`/`#FFDBB4`, 75 deg `#ADB0FF`/`#FFFD9E` (**Computed**). The reflected colour walks lime, green, mint, sky, lavender; the transmitted colour walks violet, magenta, pink, peach, pale yellow. That walk is the recognisable dichroic behaviour, and every in-between fin shows it for free.

**Complementary colours, exactly.** Because R + T = 1 at every wavelength and the colour integral is linear, the reflected and transmitted linear-sRGB colours sum to display white at every angle: (1.000015, 1.000054, 1.000016) in this note's pipeline, the residue being the colour fit's own white balance (**Computed**). Test: rgb(R) + rgb(T) = rgb(1) within 1e-6 at 0, 30, 60 and 85 degrees.

**Fitting the palette (Our reading).** The LUT bake at load picks λ0 and the side (reflected or transmitted) whose face-on hue is nearest the palette's primary, by bisection over 400 to 730 nm, then bakes 256 entries over cos θ of both colours from the real stack. The driver's palette still recolours the dash, and every in-between colour stays physical. A green primary takes the reflected side, a violet or magenta primary the transmitted side. Saturation is what physics gives (for example 0.55 for the transmitted violet at λ0 550), so the face may be paler than the palette swatch: board decision 3 in section 9. Cost of the bake: 256 angles x 81 wavelengths x 2 polarisations x 16 layers, about 660,000 two-by-two complex products, well under the load budget on the CPU.

### 4.4 Where the light comes from

On OLED black, a face that mirrors nothing is black. The family's studio is dark within 44 degrees of the view axis, and "a face tilted θ mirrors the direction 2θ off the view axis" (`docs/specs/optics.md` section 7), so **every fin turned less than about 22 degrees mirrors black**. A face-on fin therefore cannot show its reflected colour; it can only show light that passes through it. Our reading:
- **Fins are backlit.** "Light lives under the glass": a light under each fin's footprint, filtered by the stack, so a face-on fin shows the transmitted colour T(0) at the brief's 45% intensity cap. Transmitted luminance is about 1 - Y_R, for example 0.35 at λ0 550 third order.
- **The glint is reflected.** Fins between about 22 and 45 degrees mirror the studio's key strip and show a thin reflected-colour glint, R(θ) times the studio radiance. As the light rig swings with lateral G the angle band that glints moves, so the glint slides along the turning front of the arch. This replaces the brief's "accent fresnel sheen" with the real reflected colour; the glass rule forbids a painted fresnel band.
- The fin's own glass faces (n 1.52 uncoated on the back) add the ordinary Fresnel rim from the kit's glass; no extra rim is painted.

### 4.5 Fin geometry

**Computed** from the brief (28 fins, 18 x 96 px, 200-degree arc of the ellipse with semi-axes 560 and 200, parametric angle -10 to 190 degrees):
- Arc length 1333.9 px; equal arc spacing gives a step of 49.4 px. Equal parametric spacing (7.41 degrees) bunches the fins at the ends to 1.4 px apart in x: do not use it.
- Even with equal arc spacing, the two end pairs stand 7.3 px apart in x and 48.0 px in y, so their 96 px tall faces overlap when face-on. Board question 1.
- Footprint about 1138 x 331 px (fins centred on the arc). At 331 px tall the arch is far above the 42 px strobe limit, so it must never flash and never change state faster than 3 Hz (tokens).
- **Projected width of a thin slab** of width w and thickness t turned θ: w |cos θ| + t |sin θ|, not w |cos θ| (which is 0 px edge-on). With w 18 and t 1: 18.0, 16.1, 9.9, 4.1, 2.6, 1.6 and 1.0 px at 0, 30, 60, 80, 85, 88 and 90 degrees. Edge-on is the 1 px rim the brief wants, and the formula gives it without a special case.

### 4.6 Fin thresholds

The brief's θ_i = 90 deg x (1 - clamp((rpm - r_i) / band)). With r_i = idle + i (shift - idle) / 28 and a car idling at 800 with a shift point of 7000, the step is 221.4 rpm (**Computed**). With band equal to one step exactly one fin turns at a time; with band two steps, two fins share the turn and the front looks continuous. Our reading: band = 2 steps, and the last fin reaches face-on exactly at the shift rpm (r_27 = shift - band). Thresholds come from the driven car's rpm range, never from a figure in the brief.

### 4.7 What the unit tests should assert (all CPU)

- The quarter-wave closed form for N = 8: 0.998704 (catalog); R + T = 1 to 1e-12 from the matrix with T computed separately.
- Centre shift with n_eff 1.7538: 527.2 nm at 30 degrees and 503.3 nm at 45 degrees, within 1 nm of the matrix.
- Third-order stack at λ0 550: main-band 50% points 519.2 to 584.7 nm at normal incidence, within 1 nm (corrected 2026-12-01 from 510.5 to 596.0, which are the side lobes' crossings).
- rgb(R) + rgb(T) is white within 1e-6 at four angles.
- Projected width 1 px at 90 degrees and 18 px at 0.
- All 28 fins edge-on at idle; all face-on at the shift rpm; none moves at constant rpm.

## 5. Telemetry mapping

| Visual part | Input (Signals or packet) | Status | Transform |
|---|---|---|---|
| 28 fin angles | `rpm`, `idle_rpm`, `shift_rpm` | verified | θ_i from section 4.6 on the ribbon spring with feed-forward |
| Fin colour and brightness | fin angle; `throttle` | verified | LUT over cos θ (section 4.3); throttle scales the face from 70 to 100% of the 45% cap |
| Arch state at the shift point | `rpm`, `shift_rpm` | verified | Enter at shift rpm, leave below shift rpm minus 2% of max rpm, hold at least 200 ms (section 7) |
| 15-pod strip | `rpm_fraction`, `shift_fraction` | verified | Kit shift lights; strobe on the strip's own clock |
| Gear glyph | `gear` | verified | Tokens' gear change |
| Speed | `speed`, `unit` | verified | Tabular digits with hysteresis |
| Light azimuth (glint position) | `g_lat` | verified | 135 + 25 x clamp(gLat / 1.5) degrees, light spring |
| Tyre fin yaw | `tyre_slip` (tire_slip_angle_fl to _rr) | decoded from the documented field order; offset NOT confirmed (the golden packets hold 0 here; waits on real-game check C; corrected 2026-12-01) | Fin yaw = slip angle, clamped to 30 degrees. Fallback: body slip from `Signals::slip_deg` (from velocity, which the golden packets do cover; corrected 2026-12-01) for the rear pair, plus steer for the front pair, labelled MODEL |
| Tyre fin thermal step | `tyre_temp` | decoded from the documented field order; offset NOT confirmed (the golden packets hold 0 here; waits on real-game check C; corrected 2026-12-01) | The field states no unit (earlier Forza sent Fahrenheit, `telemetry.rs`); a 3-step scale. Fallback: no step drawn |
| Tyre fin amber/red rim | `tyre_slip_ratio` (or `tyre_combined_slip`) | decoded from the documented field order; offset NOT confirmed (the golden packets hold 0 here; waits on real-game check C; corrected 2026-12-01) | Amber from 0.10, red from 0.20 (proposed thresholds, step 1 tunes). Fallback: none cheap; rim off |
| Front tyre caution rim | `brake` | verified | Rim alpha follows brake above 0.6 |
| Dimming pad under gear and speed | `OemDashOpaquePct` (config) | verified | Alpha up to 140 x (1 - scrim) |
| Show and hide | `race_on` | verified | Show over 200 ms, hide in one frame |
| Optional sun heading | `yaw` (raw packet field; corrected 2026-12-01 from `orientation`) | decoded from the documented field order; offset NOT confirmed (the golden packets hold 0 here; waits on real-game check C; corrected 2026-12-01) | See replacement idea 1b below |

**What the game cannot send.** The benchmark is lit by the world; the game sends no sky, sun, weather or viewer.
1. **The sun and sky that light the fins, and the viewer walking past.** (a) **Recommended:** the studio key light stands in for the sun and swings with lateral G, so the reflected glint walks along the fins exactly as Carpenter's fins change for a passer-by. (b) The car's heading (raw `yaw`, decoded, offset waits on check C; corrected 2026-12-01) sets the key light's azimuth like a fixed sun, so turning a corner sweeps the glint round the arch; it must still be still at constant input.
2. **The coloured shadows thrown on the wall (B4).** (a) **Recommended:** a faint cast of each face-on fin's transmitted colour on the black behind it, offset away from the key light by the light azimuth and capped at 8% intensity (MODEL of a cast, drawn under the glass). (b) The complementary reflected colour cast on the dimming pad's edge as a single soft band, only while the arch is face-on.
3. **Weather and time of day changing the work.** (a) **Recommended:** none; the arch must stay still at idle. (b) `puddle` and `rumble_strip` (decoded; offsets wait on check C) could ripple the cast of idea 2a for a moment. Not recommended for the first build.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near max:** if shift - idle is under 28 x 25 rpm, all fins share one threshold band from idle to shift; if max rpm is 0, all fins stay edge-on and the pod strip is dark. Guard the division by the band.
- **Very high-revving (12,000+) and diesels (4,500):** the thresholds scale with the car's own range (step 400 rpm at 12,000 idle 800, 132 rpm at 4,500 idle 800); nothing changes in the drawing.
- **EVs:** single gear, odd rpm, no idle: thresholds from 0 to max rpm; the shift state needs a shift rpm, so it only shows if the car reports one.
- **Reverse, neutral, gear above 10:** the glyph shows R, N or two digits; the fins follow rpm.
- **mph and km/h:** unit label from `unit`. The dash shows no power, so hp and kW do not arise.
- **Limiter bounce (about 50 rpm a frame):** the last fin's threshold and the arch state both need hysteresis, or the arch-wide state change flickers at the bounce rate, which would break the 3 Hz rule for large areas. Enter at shift rpm, leave 2% of max rpm lower, minimum hold 200 ms. Speed digits held by hysteresis.
- **Spikes, crashes, airborne:** fins follow rpm only, so a crash does nothing odd; clamp the light azimuth (tokens already clamp at 1.5 g); tyre fin yaw clamped to 30 degrees; slip ratio spikes when airborne, so hold the rim off while all four suspensions are at full droop (decoded; offset waits on check C) or simply rate-limit it.
- **Stale or paused stream:** the app hides the dash.
- **Palette extremes and random palettes:** the λ0 fit always finds a physical colour (section 4.3); purples come out darker (luminance 0.11 to 0.15 on the reflected side), so prefer the transmitted side for them. A primary that physics renders paler than its swatch is expected, not a bug.
- **Brand shift colours near red:** "no large saturated-red area ever flashes; red washes are steady ramps" (tokens). If the arch's shift state uses the palette's shift colour and it is within 15 degrees of red, ramp over 150 ms instead of the one-frame step.
- **Font swap:** gear and speed sit on the dimming pad, not under any fin, so a wider font cannot collide with glass.
- **Reduced flash:** the strip breathes at 2 Hz; the arch's state change becomes a 300 ms ramp; no other change.
- **Colour-only cues and colour vision:** fin angle (width) carries rpm without colour; the shift state must also change something other than hue (recommended: the backlight moves to the front, section 7, which also changes luminance). Tyre slip rims add a width step, not only amber and red.

## 7. Signature moments

**Limiter and shift point.** Only the 15-pod strip strobes (10 Hz, 50% duty, starting lit at the shift point on its own clock; 2 Hz breath in reduced flash). The arch changes once and holds.
1. **Recommended: the complement flip.** Below the shift point the fins are backlit and show the transmitted colour. At the shift rpm the light under the fins goes out and a key light on the viewer's axis comes on, so in one frame the whole arch shows the reflected colour, the exact complement (rgb(R) + rgb(T) = white, section 4.3), and holds it steadily until the rpm leaves the hysteresis band. It is the benchmark's two-colour property shown as a state, with no painted colour. The palette's shift colour stays on the pod strip.
2. The brief's version: the arch steps from primary to the palette's shift colour. Simple and on palette, but the shift colour is painted, not a stack colour; it would need its own λ0 fit (a second LUT) to stay physical.
3. A flip-disc version: the 15 pods are small fins that flip face-on and edge-on at 10 Hz (one frame per flip, each stopping at its post, section 1). On a 42 px strip this is a strobe made of rotation; at 60 Hz it is simply on and off frames.

**Gear change.**
1. **Recommended: the falling-rpm wave**, as the brief says. On an upshift the rpm drops, so the fins from the right end roll back edge-on, each sweeping its colour back from face-on to grazing as it turns; the ribbon spring settles in 52 ms, so nothing lags the engine. The new glyph enters on the tokens' gear change.
2. A glint run: at the gear change the key light makes one pass along the turning front only (the fins that are moving), as the light rig already does in a corner. It is light, not an added motion, but it adds a transient; it must be left out in reduced flash.
3. A flip-disc settle: each fin that returns edge-on stops against a virtual post with a one-frame 2-degree rebound. This is added motion and the tokens forbid smoothing beyond the springs; only with the board's approval.

## 8. What it needs from the 4K library

**The pre-build kit:** none. PREBUILD.md (PR #18 branch) lists DichroicLouvre as "procedural only by its brief", and `kits.rs` names it among the dashes with nothing to make; there is no `assets/clusters/dichroic_louvre/prebuild/` on that branch.

**Shared parts it can reuse:** the `liquid_glass` studio environment (`assets/clusters/liquid_glass/studio_env.png`, Blender studio with its ComfyUI panorama) for the key strip that the fins glint in and for the glass rims; the MSDF atlases for Saira Condensed, Saira and Titillium Web that the pilot already loads; the kit's `spectrum_to_linear_srgb`, `cie_xyz`, `fresnel_dielectric` and `OpticalGlass`.

**What it still needs:**
LIBRARY GAP (CLOSED 2026-12-01: `fh6_kit::optics::multilayer`, `quarter_wave_stack`, `multilayer_colours`, `stack_effective_index`, `angle_shifted_wavelength` and optics.md §9 "Multilayer stacks" exist on main, commit f20d1e56, with the tests of section 4.7): a multilayer interference stack in the kit and optics.md: reflectance and transmittance of N layers by the characteristic (transfer) matrix, s and p averaged, with the tests of section 4.7 (Rust, kit route (d), the coordinator schedules it). `thin_film_reflectance` handles one film only.
LIBRARY GAP: a computed dichroic table for review and goldens, 256 cos θ by 34 design wavelengths (400 to 730 nm in 10 nm steps), linear sRGB of R and T, 16-bit, from the third-order stack (CPU, asset-forge prebuild beside the liquid-metal thin-film tables). The dash bakes its own row at load; the table lets the board and the reviewer see every palette's walk.
LIBRARY GAP (optional): a turntable sprite sheet of one uncoated 18 x 96 px glass fin with a 1 px thickness and eased edges, 0 to 90 degrees in 2-degree steps, 2x master, lit by the shared studio (Blender), for the edge and bevel highlight only; the coating colour is added by the dash from the stack. The analytic quad of the brief is the default; this sheet only helps if the board finds the edge-on rim too thin to read as glass.

## 9. Departures and open questions for the board

1. **End fins overlap.** On a 200-degree arc the first and last pairs stand 7.3 px apart in x and 48 px in y, so 96 px faces overlap. Options: a 180-degree arc (the end pairs then meet horizontally), shorter end fins, or fins turned radially rather than vertical at the ends. Equal arc spacing (49.4 px) in every case. (corrected 2026-12-01, **Computed** with face-on 18 × 96 rectangles: a 180-degree arc still overlaps its two end pairs, by up to 4.3 px, because the ellipse is near vertical at its ends; radial fins on the 200-degree arc clear by only 0.9 px; a 160-degree arc (parameter 10 to 170 degrees, step 44.1 px) with vertical fins clears every pair by at least 8.5 px. Recommended if the arch is kept: the 160-degree arc. Section 0.6 proposes two louvre towers instead, after the sibling check.)
2. **The stack.** The catalog's first-order stack reflects near-white yellow (luminance 0.98); recommend a third-order stack (section 4.3). The catalog row's formula and its 0.998704 stay as tests; the row should add that the drawn stack is third order. The lead reports it.
3. **Physics or palette.** The LUT fits λ0 to the primary, so the hue matches but the saturation is the stack's. If the board wants the swatch's exact saturation, that is a painted tint, which the Liquid Glass category rule forbids.
4. **Face-on fins cannot show their reflected colour** on a dark-field studio (section 4.4). Recommend backlit fins showing the transmitted colour, with the reflected colour as the glint and as the shift state.
5. **The accent sheen.** The brief's "accent only in a grazing fresnel sheen" is a fresnel band, which the glass rule forbids; recommend the real reflected glint, whose colour is R(θ). Accent can stay on the glint's brightest point if the board wants a palette role there.
6. **Throttle brightness against the 45% cap.** Map throttle to 70 to 100% of the capped face intensity, so a full-throttle face is at 45%, not above it.
7. **Projected width.** Use w |cos θ| + t |sin θ| (section 4.5).
8. **Shift colour near red.** A one-frame arch-wide step to a red brand shift colour breaks the steady-ramp rule; ramp it, or use recommendation 7.1.
9. **Tell it apart from its siblings.** `ShibuyaChromaticPrisma` throws a fan of spectral lines from one prism; `KineticLiquidMetal` shows a continuous thin-film rainbow over a metal blob; this dash shows two complementary colours per pane, set by each fin's angle, on a ring of hairlines. At thumbnail size its signature is the regular comb of fins, half lines and half panes.
10. **Second benchmark.** Step 1 can look for photographs of Carpenter's dichroic louvre window (ArchDaily's 10 m window) and of the Dichroic Light Field at night, which is closer to OLED black than the daytime photos.

## 10. Sources

**Benchmark and art**
- Architect, A. Seward, "Bending Light" (2017): https://www.architectmagazine.com/technology/lighting/bending-light_o/
- ArchDaily, T. Schielke, "Light Matters: Glass Beyond Transparency with James Carpenter" (2013): https://www.archdaily.com/454892/light-matters-glass-beyond-transparency-with-james-carpenter
- Colossal, Chris Wood (2022): https://www.thisiscolossal.com/2022/06/chris-wood-dichroic-glass-installation/
- Colossal, Chris Wood (2017): https://www.thisiscolossal.com/2017/02/new-geometric-dichroic-glass-installations-by-chris-wood/
- Studio Olafur Eliasson, Harpa facades: https://olafureliasson.net/artwork/facades-of-harpa-reykjavik-concert-hall-and-conference-centre-2005-2011/
- Studio Olafur Eliasson, Colour square sphere (2007): https://olafureliasson.net/artwork/colour-square-sphere-2007/

**Physics**
- Edmund Optics, D. Obeid, "The Importance of Optical Filter Orientation, Angle of Incidence, and Cone Half Angle": https://www.edmundoptics.com/knowledge-center/application-notes/optics/optical-filter-orientation/
- Wikipedia, Dielectric mirror: https://en.wikipedia.org/wiki/Dielectric_mirror
- Wikipedia, Distributed Bragg reflector: https://en.wikipedia.org/wiki/Distributed_Bragg_reflector
- Wikipedia, Dichroic glass: https://en.wikipedia.org/wiki/Dichroic_glass
- Repo: `docs/specs/optics.md` sections 5, 7, 8 and 9 (and its sources S10, S11, S14, S15); `crates/fh6-kit/src/optics.rs` (`thin_film_reflectance`, `cie_xyz`, `spectrum_to_linear_srgb`); `docs/design/TOKENS.md` (motion, light, strobe rules)

**Rotating elements**
- Hackster, M. Saj, "Flip-disc Display: How it Works and How it is Built" (2023): https://www.hackster.io/MarcinSaj/flip-disc-display-how-it-works-and-how-it-is-built-057045
- Wikipedia, Flip-disc display: https://en.wikipedia.org/wiki/Flip-disc_display

**Images (Wikimedia Commons)**
- https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_reflection_vs_transmission_CC-BY-SA_4.0.webp (CC BY-SA 4.0)
- https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_75mm_reflection_dark_background_PC221874.webp
- https://commons.wikimedia.org/wiki/File:Dichroic_color_wheel_75mm_transmission_PC221862.webp
- https://commons.wikimedia.org/wiki/File:Dielectric_filter_tilted.gif (CC BY-SA 3.0)
- https://commons.wikimedia.org/wiki/File:Dichroic_filters.jpg (public domain)
- https://commons.wikimedia.org/wiki/File:Dichroicmirror.JPG (CC BY-SA 3.0)
- https://commons.wikimedia.org/wiki/File:DBR_SEM.jpg
- https://commons.wikimedia.org/wiki/File:Lycurgus_Cup_red_BM_MME1958.12-2.1.jpg
