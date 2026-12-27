# StarSailOrigami: research note

Build #70, catalog row 43, category Apple Vision, Target `concept`, family Sci-Fi, views cockpit and hood (cockpit anchor (1920, 1835), envelope −720, −320, 1440 × 560; hood anchor (1920, 1760), envelope −880, −220, 1760 × 400; `docs/design/TOKENS.md` Layout), new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on the linked page on 2026-11-28 (the page is named in the line and listed in section 10). **Computed** means worked out here with `python3 -I` and numpy, inputs shown. **Our reading** is a conclusion or proposal for this dash, open to the direction check. Anything not confirmed says "unconfirmed" and what step 1 must check.

Rules carried over. Family (`docs/design/families/sci-fi.md`, FUI dialect): hairline structure, procedural geometry, rationed greeble, glitch only as an event, the screen as a three-state machine (initial, action, loop). Category (CATALOG, Apple Vision, and its category note for this dash): the sail's panels sit at real depths behind a glass capsule, shown by parallax in both views; the capsule is the kit's clear optical glass (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`): no frost, no flat tint, no painted rim, no fresnel band. The fold follows the maths row.

## 1. The benchmark

**One benchmark: the Miura-ori "2D Array" of Japan's Space Flyer Unit (SFU), the planar structure deployed and stowed in orbit in 1995.** It is the only flown hardware that is exactly this dash's figure: a Miura-folded sheet of rigid parallelogram panels opened in space by one motion.

- SFU was launched on 18 March 1995 on H-II test vehicle No. 3, flew at 486 km, and was retrieved by the Space Shuttle (STS-72) on 13 January 1996; its payload list includes "2DSA (Two Dimensional Solar Array Experiments)" (Cited, ISAS SFU page).
- "The Space Flyer Unit (SFU), a satellite for space experiments and observations launched in 1995, used the Miura fold as a method of deploying and stowing a planar structure", and "experiments have been successfully conducted in space on the deployment and stowage" (Cited, Highlighting Japan, December 2021). JPL also says "in 1995 a solar panel with this design was unfolded on the Space Flyer Unit" (Cited, JPL 2014). Wikipedia dates the deployment 1996 (Cited, Miura fold): the 1995 date from ISAS and JPL is kept; step 1 may settle it from JAXA's 2DSA results.
- The fold was devised in 1970 by Kōryō Miura "during research on deployable structures in space" (Cited, Highlighting Japan); the reference report is Miura (1985), ISAS Tech. Report 618 (Cited as a reference in Wikipedia, Miura fold; not opened).

What makes a Miura-ori sheet recognisable (the review measures the render against these):

| # | Feature | Label and source |
|---|---|---|
| B1 | **A checkerboard of identical parallelograms.** When opened it "appears to be divided evenly into a checkerboard of parallelograms" | Cited, JPL 2014 |
| B2 | **Straight creases one way, zigzag creases the other.** Along the straight lines each panel mirrors its neighbour; along the zigzags each panel is a translated copy | Cited, Wikipedia, Miura fold |
| B3 | **Mountain and valley alternate.** Each zigzag line is all mountain or all valley, alternating from one zigzag to the next; each straight line alternates mountain and valley | Cited, same page |
| B4 | **Rigid panels.** It is rigid origami: every parallelogram stays flat during the whole motion, so it suits rigid solar panels | Cited, same page |
| B5 | **One motion, one input.** It unfolds "in one motion by pulling on its opposite ends"; "only one input is required to deploy it" | Cited, Wikipedia; JPL 2014 |
| B6 | **It shrinks both ways at once.** Opening it in one direction opens it in the other (negative in-plane Poisson ratio, always) | Cited, Schenk and Guest 2013, Fig. 2 |
| B7 | **The packed stack is only as thick as the panels** | Cited, Wikipedia, Miura fold |
| B8 | **Light picks out the facets.** Neighbouring panels face four different directions, so under one light the sheet reads as alternating bright and dark tiles that swap as it folds | Our reading of B2, B3 and the geometry in section 4 |

**The material reference is a different object: IKAROS.** The brief calls IKAROS "Miura-ori"; it is not. JAXA folded its sail "by wrapping around the cylindrical body", released four weights, let the sail pull out into a cross shape, then let it expand to the square by spin (Cited, Highlighting Japan, its four-step deployment). Its sail is a 7.5 µm polyimide sheet, 20 m on the diagonal (14 m sides), about 10 g per m², with thin-film solar cells and 80 liquid-crystal panels whose reflectance steers it; it spun at 20 to 25 rpm during deployment and the measured photon thrust was 1.12 mN (Cited, Wikipedia, IKAROS). The DCAM2 photographs, taken by a spring-ejected camera, show "the IKAROS solar sail fully deployed": a square silver sheet on black (Cited, The Planetary Society, 15 June 2010; JAXA press release 16 June 2010). So: **the SFU fold is the geometry, the IKAROS membrane is the surface.** Catalog correction 1 (section 9).

**Real sail material (for the facet surface).** Sail-quality membranes are thin aluminised polyimide: NASA Langley measured 25 µm aluminised Kapton membranes and notes they are hard to measure "due to their reflectivity and flexibility" (Cited, NTRS 20040066101 abstract). Our reading of the DCAM2 views: a mirror-like, faintly crinkled sheet that looks dark where it mirrors black space and flares where it mirrors the Sun. NASA titles its ACS3 sighting guide "Like a Diamond in the Sky" (Cited page title, NASA ACS3 page), the glint of a specular sail as it turns. The exact coatings of IKAROS and ACS3 are unconfirmed here; step 1 checks them.

**Other deployables, for contrast, not the benchmark.** ACS3 (launched 23 April 2024) pulls four triangular sail quadrants into a 9 m kite on 7 m carbon-composite booms, about 80 m² (Cited, The Planetary Society, ACS3). The Starshade folds its inner optical shield in a spiral wrap with 24 petals around it (Cited, JPL Education, Starshade). The BYU and JPL array (2.7 m packed, 25 m open) uses a flasher fold, explicitly "not a Miura fold" (Cited, JPL 2014). None is a Miura sheet, so they stay as mood references.

**Better target?** None found. The SFU array is the exact geometry; its photos are scarce (one JAXA photo on the Highlighting Japan page). Step 1 looks for JAXA 2DSA deployment frames.

**Sibling separation.** `GeodesicWell` is a stroke lattice dented into a well, `Lightpainter` a light trail on a dark road, `TreadSeismograph` four strip-chart ribbons, `VisionSpatialGlass` four clear panes in a triptych; this dash is the only one whose figure is filled, shaded facets in a zigzag checkerboard. In the Sci-Fi family `SolarisWarpCore` draws two plasma columns in coil hoops and `AeroPlasmaBlade` vortex spirals over a delta wing; neither has a sheet. `Gt3RsApogee` (Supercar) already owns gold MLI foil and a star field, so this sail stays silver aluminised film, never gold. Thumbnail test (Our reading): "a wide horizontal pleated sheet of alternating light and dark tiles behind a small glass capsule".

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: SFU with its Miura-fold planar structure (JAXA), second carousel image | not known | [Highlighting Japan](https://www.gov-online.go.jp/eng/publicity/book/hlj/html/202112/202112_05_en.html) |
| 2 | IKAROS illustration, and its four-step deployment photos | not known | same page |
| 3 | A Miura-folded map | not known | same page |
| 4 | Miura crease pattern (84° and 96°) and the folding animation | Commons files on the page | [Wikipedia, Miura fold](https://en.wikipedia.org/wiki/Miura_fold) |
| 5 | Unit cell a, b, γ, θ and H, S, V, L at θ = 0, π/4, π/2 (Fig. 1) | PMC figure | [Schenk and Guest 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3587190/) |
| 6 | Poisson ratio plot (Fig. 2); 9 × 9 sheet twisting and saddling (Fig. 3) | PMC figures | same |
| 7 | IKAROS from DCAM2, 32-frame animation | https://planetary.s3.amazonaws.com/web/assets/pictures/20121118_ikaros_animation_DCAM_renzoku.gif | [Planetary Society 2552](https://www.planetary.org/articles/2552) |
| 8 | IKAROS sail, distant DCAM2 view | not known | [image page](https://www.planetary.org/space-images/ikaros-sail-from-dcam2) |
| 9 | IKAROS close-up, membrane near the body | not known | [image page](https://www.planetary.org/space-images/ikaros-spacecraft-from-dcam2) |
| 10 | JAXA separation-camera images of the membrane | not known | [JAXA press release](https://global.jaxa.jp/press/2010/06/20100616_ikaros_e.html) |
| 11 | ACS3 concept art and the Langley deployment test | not known | [Planetary Society, ACS3](https://www.planetary.org/space-missions/acs3) |
| 12 | Starshade origami model and petals | not known | [JPL Education](https://www.jpl.nasa.gov/edu/resources/project/space-origami-make-your-own-starshade/) |
| 13 | BYU and JPL origami array prototype | not known | [JPL image page](https://www.jpl.nasa.gov/images/pia18655-power-origami/) |
| 14 | CRUQS quadrant-photodiode sun sensor | not known | [NASA Tech Briefs](https://www.techbriefs.com/component/content/article/16975) |
| 15 | Miura unit cell in a bar-and-hinge model (Fig. 1a) | arXiv figure | [Li et al. 2024](https://arxiv.org/html/2409.08064) |

Drive `references` folder (SOURCES.md lists every URL for the PC to fetch): https://drive.google.com/drive/folders/1cQJzGkElCVEbvtYuvofHBhCWJmbR2-OY. No image bytes were saved by this cloud run; one direct image URL (row 7) is known.

## 3. How the real thing behaves, with motion notes

The SFU array and IKAROS deployed once each; no deployment timing for the 2DSA was found (unconfirmed). Every dash state below is **Our reading**, built on the fold's single degree of freedom (B5, section 4) and the TOKENS motion rules (Cited, `docs/design/TOKENS.md`).

- **Start-up.** Gear and speed live from frame 1. The capsule materialises by ramping its glass thickness over 200 ms (the Liquid Glass pilot's rule P9, "materialise, don't fade"), then the sail opens from the 180 px stack to live rpm on the `ribbon` spring. The ignition sweep (350 ms up, 300 ms down, first `IsRaceOn` 0 → 1 only) runs the sail to full span and back once: the only time the sail moves without the engine, like a deployment test.
- **Idle.** At idle rpm f = 0, so the sail is the 180 px stack and holds still. Facets do not shimmer; with zero G the light holds still, so nothing moves.
- **Cruise.** The span follows rpm; at steady rpm and G every facet is still. The four facet families hold four steady brightnesses (section 4).
- **Pull to the limiter.** The span grows linearly with rpm. Because the fold is one degree of freedom, all 48 facets turn together; the brightness pattern changes slowly for most of the pull and fast in the last 10% of span, where θ falls from 41.7° to 0 (section 4). Just before the shift point one facet family passes through the key light's half vector and glints (section 4, "the glint").
- **Limiter.** Deploy lock: the sheet is flat, every facet has the same normal, so the whole sail turns one even tone. Only the 16-pod strip strobes (10 Hz, 50% duty; 2 Hz breath in gentle mode).
- **Gear change.** The rpm drops, so the sail retracts on the `ribbon` spring with feed-forward. The numeral follows TOKENS (old glyph to 0.92 and out in 50 ms, new from 1.12 with a 24 px slide on `fast`, one-frame 60% rim flash). Flourish options in section 7.
- **Braking.** Felt force points forward; the light swings only with lateral G (the rig), so braking changes only the rig's lean and the sun-sensor spot.
- **Drift and lateral G.** The light's azimuth swings up to 25° at 1.5 g, so highlights roll across the sail (brief). In the computed case a family that is dark at one azimuth is lit at another (section 4 table).
- **Reverse and neutral.** The sail follows rpm as always; R and N are glyphs.
- **Airborne.** Felt G near zero, so the light returns to its rest azimuth on the `light` spring; nothing else changes.
- **Shut-down.** Hide in 0 ms, show over 200 ms (AGENTS rule 9, as cited in the sibling notes).

## 4. The maths and physics

**The model (catalog row, checked).** Rigid origami, the Miura-ori unit cell of Schenk and Guest: a parallelogram facet with sides a and b and acute angle γ, and "the dihedral fold angle θ ∈ [0, π/2] between the facets and the xy plane" (Cited, Schenk and Guest 2013, Unit Cell Geometry). The equations on the PMC page are images; the same four formulas, attributed to Schenk and Guest, are in text in Li et al. 2024, eqs. 1 to 4 (Cited):

- H = a sin θ sin γ
- S = b cos θ tan γ / √(1 + cos²θ tan²γ)
- L = a √(1 − sin²θ sin²γ)
- V = b / √(1 + cos²θ tan²γ)

**The catalog's formulas are right, with two notes.** (1) θ = 0 is flat and θ = π/2 fully folded (Cited, Li et al.: "from a flat state (θ = 0) to a fully folded state (θ = π/2)"). The brief's "rpm / shift rpm → 0..90 deg" runs the other way and must be read as the opening angle 90° − θ (correction 2). (2) S and L are half the unit cell: the lattice vectors are 2S and 2L (Cited, Li et al., Bloch basis a₁ = [2S, 0], a₂ = [0, 2L]; and Schenk and Guest Fig. 4, κxx = dρxx/2S). One facet spans S across the span direction, so 24 panels in a row span 24 S.

**Computed, a = b = 1, γ = 60°, θ = 30°:** H = 0.433013, S = 0.832050, L = 0.901388, V = 0.554700. The row's 0.4330, 0.8321 and 0.9014 are correct.

**Edges keep their length (Computed).** Each facet is spanned by u = (S, V, 0) and w = (0, L, H). Then |u|² = S² + V² = b² and |w|² = L² + H² = a² exactly, and u·w / (ab) = VL/(ab) = cos γ, since (1 − sin²θ sin²γ) / (1 + cos²θ tan²γ) = cos²γ. Over θ from 0 to 90° in 0.05° steps the largest edge error was 2.2e−16 and the largest sector-angle error 2.2e−16 rad. A full 2 × 2 cell built from these vertices kept all 16 edges to 3.3e−16 and every facet planar to 1e−16 at θ = 0, 30, 60, 86.18 and 90°. The row's "every facet edge keeps its length at every fold angle" holds.

**Poisson ratio (Cited and Computed).** Schenk and Guest give ν_SL = −cos²θ tan²γ (Fig. 2 caption). At θ = 40°, γ = 60°: −1.76047, and a numerical −d ln L / d ln S gives −1.76047 too. At θ = 30°: −2.25000. The row is correct.

**The inverse that keeps the tach linear.** With s = S / b: s²(1 + c² tan²γ) = c² tan²γ, so

θ(S) = arccos( s / (tan γ √(1 − s²)) ), valid for 0 ≤ s ≤ sin γ (s = sin γ is flat).

Round trip over 0 to 90°: largest error 9.4e−14 rad; θ(0.832050) = 30.000000° (Computed).

**The dash's numbers (Computed; a = b assumed, the board may choose a).** For a 1360 px full span with 24 panels at γ = 60°: S_flat = b sin γ = 56.667 px, so b = 65.433 px. The 180 px stack is S = 7.5 px, which is θ_max = 86.1804°: a zero-thickness sheet would close to 0 px, so the 180 px stack reads as 24 panels of 7.5 px thickness (B7). With span W = 180 + 1180 f for the rpm fraction f:

| f | Span (px) | θ | H, real depth (px) | Sheet height 2L (px) |
|---|---|---|---|---|
| 0 | 180 | 86.180° | 56.54 | 65.87 |
| 0.25 | 475 | 79.443° | 55.71 | 68.65 |
| 0.50 | 770 | 71.046° | 53.59 | 75.08 |
| 0.75 | 1065 | 57.806° | 47.95 | 89.04 |
| 0.90 | 1242 | 41.742° | | |
| 0.95 | 1301 | 31.346° | | |
| 0.99 | 1348 | 14.852° | | |
| 1.00 | 1360 | 0° | 0 | 130.87 |

A fold angle linear in rpm (the brief's Telemetry line) would make the span non-linear: at 25%, 50% and 75% of the rpm the span would be 868, 1216 and 1332 px instead of 340, 680 and 1020 (spans measured from 0 here, Computed). So the span must be the linear quantity and θ comes from the inverse, as the catalog row says. The sheet also grows in height from 66 to 131 px as it opens (B6, negative Poisson ratio), a real cue the board can use.

**Facet normals as functions of θ (Computed, closed form checked to 1.8e−14).** With D = 1 + cos²θ tan²γ, the four facet families have

n = ( σ sin θ / √D,  ρ sin θ cos θ tan γ / √D,  cos θ ),

with σ = (−1)^(i+j) and ρ = (−1)^(j+1) for the facet in column i and row j of the construction above (x along the span, y across it, z towards the viewer; flip ρ for the screen's y-down axis). The tilt of every facet from the screen plane is exactly θ.

**Lambert shading.** E = E₀ max(0, n·l). The key light is the kit's one virtual light (`common::VirtualLight`): azimuth −135° + 25° clamp(g_lat / 1.5, −1, 1), clockwise on the screen from 3 o'clock, so it starts at the upper left (Cited, optics.md §7 and the code), elevation 40° (`light.elevationDeg`, data/design_tokens.json). So l = (−0.54168, −0.54168, 0.64279) at rest. E / E₀ by family (σ, ρ), Computed:

| θ | (+,+) | (+,−) | (−,+) | (−,−) |
|---|---|---|---|---|
| 0° (flat, deploy lock) | 0.6428 | 0.6428 | 0.6428 | 0.6428 |
| 30° | 0.1811 | 0.6318 | 0.4816 | 0.9323 |
| 60° | 0 | 0.2739 | 0.3689 | 0.9831 |
| 86.18° (stack) | 0 | 0 | 0.5178 | 0.6417 |

At rest the (+,+) family goes dark for θ above 40.27° and the (+,−) family above 71.54°; the other two never go dark. At 1 g of lateral G (azimuth −110° or −160°) the dark limits move to 41.35° and 82.13°, or 44.41° and 59.94°, so the dark-to-lit flips move with the corner (brief, "highlights roll"). At flat every facet equals sin 40° = 0.6428: this is the physical "all 48 facets face the light together" of the brief. The brief's cap (fill at 35% luminance or less) is met by fill = 0.35 E/E₀, since E/E₀ never exceeds 1 (largest computed 0.9993); at deploy lock the fill is 0.225.

**The glint (Computed).** A mirror-like facet flares when its normal meets the half vector h = (l + v)/|l + v| (optics.md §7, GGX lobe), with v = (0, 0, 1). At rest h stands 65° above the screen. The (−,−) family comes within 5.27° of h at θ = 24.94°, which is f = 0.970 of the span: the sail glints just before the shift point, without any added effect. At 1 g left or right this moves to θ = 24.07° (5.19° off h, f = 0.972) or 21.07° (15.20° off, f = 0.979). Once flat, the whole sheet shares one normal, so in this orthographic view a directional light gives one uniform specular value, never a band: a specular "sheet that crosses the sail" (brief) is not optics; see section 7.

**Parallax from real depth (Computed).** Ridges stand H above valleys: 56.5 px at the stack, 48.0 px at f = 0.75. Tilting the view by δ moves ridges against valleys by H sin δ: 0.99 px at 1°, 2.96 px at 3° for H = 56.5. The brief's "up to 3 px" is therefore a 3° tilt of a sheet that is really 56 px deep, and the parallax shrinks to zero as the sail flattens. The capsule sits in front at its own depth and the gear on the bus at a third, which the category's "two or more real depths" needs.

**Tests the unit tests can assert (all Computed, f64):** dims(1, 1, 60°, 30°) = (0.433013, 0.832050, 0.901388, 0.554700) to 1e−6; |u| = b, |w| = a and the sector angle = γ to 1e−12 for θ over 0 to 90°; ν_SL(40°) = −1.76047; θ(S(θ)) = θ to 1e−9; θ at a 180 px stack (b = 65.433, 24 panels) = 86.1804°; span linear in f to 1e−9 px; n·l at θ = 30° for the four families = 0.1811, 0.6318, 0.4816, 0.9323; all four equal to sin 40° at θ = 0; closest approach to h at θ = 24.94°.

**Cost.** 48 quads, four normals per frame (one θ), 48 dot products, plus the capsule glass: well under 0.1 ms (Our reading; step 1 benches it).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Sail span (rank 3, the tach) | `rpm`, `idle_rpm`, `max_rpm`, shift rpm | verified | f = (rpm − idle) / (shift − idle), clamped; W = 180 + 1180 f on `ribbon` with feed-forward; θ = θ(W/24) |
| Hairline rpm scale under the sail | `max_rpm`, shift rpm | verified | ticks at equal spans, since the span is linear |
| 16-pod strip (Z1, 36 px) | `rpm` | verified | outside-in per TOKENS; strobe 10 Hz at the limiter only |
| Facet shading | `g_lat` (felt G = −acceleration_x) | verified | light azimuth from `common::VirtualLight`; E = E₀ max(0, n·l) |
| Gear on the bus | `gear` | verified | R, N, 1 to 10, 11+ as the number |
| Speed (rank 2) | `speed`, unit | verified | tabular, 0.6 hysteresis |
| Sun-sensor G meter (rank 4) | `g_lat`, `g_long` | verified | spot at the felt G, 500 ms trail; four quadrant fills computed as the real sensor's difference over sum (section 7, idea for the meter) |
| Parallax tilt of the sail layer | `orientation` pitch and roll | decoded, offset confirmed at check C | up to 3° view tilt, shift = H sin δ; fallback: TOKENS `motion.springs.parallax` from felt G (verified) |
| Bus crescent | `boost` | verified | intensity of an instrument light under the capsule; the glass itself stays physical |

**What the game cannot send** (benchmark parts the telemetry cannot drive; recommended idea first):

1. **The Sun.** (a) **Recommended: the felt G is the Sun** (brief): the light vector and the sun-sensor spot come from G. (b) The Sun follows the car's yaw (`orientation` yaw, decoded): the light turns as the car turns, labelled MODEL.
2. **The power the array makes (SFU 2DSA, IKAROS thin-film cells).** (a) **Recommended: engine power as array output.** `power` (verified) lights a thin cell strip on the bus from 0 to the session's peak power, labelled as engine power. (b) `torque` (decoded; fallback power × 60 / (2π rpm)) fills the same strip.
3. **IKAROS's 80 reflectance-steering panels.** (a) **Recommended: steering by the edge.** `steer` (verified) dims the outer facets on the inside of the turn by up to 40%, as IKAROS turned by changing the reflectance at its edge. (b) `yaw_rate` (decoded) does the same from the car's real rotation.
4. **The spin that holds IKAROS flat.** (a) **Recommended: none;** a spinning sail would fight the gear for attention. (b) `wheel_speed` (decoded) turns a 1 px index tick on the sun-sensor ring.
5. **Radiation-pressure thrust (1.12 mN).** (a) **Recommended: longitudinal G as thrust:** the sail's two outer edges, the only emissive parts (brief), brighten with forward felt G. (b) `throttle` (verified) does the same, labelled.
6. **Dust counters (ALADDIN).** (a) **Recommended: smashables as dust hits.** `smashable_vel_diff` (decoded) marks one facet with a 1 px neutral pinhole for 600 ms. (b) `surface_rumble` (decoded) adds a faint crinkle shimmer to the facet nearest that wheel.
7. **The trajectory (Venus flyby).** (a) **Recommended: lap progress as an arc** under the sun sensor from `current_lap` and `lap_number` (decoded); fallback a session timer from the timestamp. (b) None.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near or above max:** guard the division; f = 0, the sail stays a stack, gear and speed still drawn.
- **12,000+ rpm and 4,500 rpm diesels:** scales from the car's idle and shift rpm only; the span is linear in either case.
- **EVs (single gear, no idle, odd rpm):** idle taken as 0; if rpm stays flat while speed rises, f follows power ÷ session peak power, labelled.
- **Reverse, neutral, gear above 10:** R, N, 11+ as the number.
- **mph and km/h, hp and kW:** speed follows config; power only drives a relative strip.
- **Limiter bounce (about 50 rpm a frame):** this matters more here than in most dashes, because near full span θ is very sensitive: from f = 0.99 to 0.995 θ moves from 14.85° to 10.59° (Computed). Recommended: a deploy-lock latch at f ≥ 0.985 that holds θ = 0, released below f = 0.95, and 120 rpm off hysteresis on the pods (TOKENS). Without it the whole sail would flicker between tones, which would break the flash rule.
- **Spikes and crashes (huge G):** the light clamps at 1.5 g (VirtualLight); a jump over 3 g in a frame holds the light for 200 ms.
- **Airborne:** light relaxes to rest; nothing else.
- **Stale or paused stream:** the app hides the dash; on resume no sweep.
- **Palette extremes and random palettes:** facets are neutral film tones scaled by E; rims and the lock tint use palette roles; a 1 px dark keyline keeps a bright primary readable over lit facets.
- **Font swap:** gear and speed take the user's font; labels stay the family's.
- **Cockpit and hood:** 1360 px fits both envelopes (1440 and 1760); in the hood view the envelope is 400 px tall, ample for a 131 px sheet. Parallax runs in both views (category note).
- **Reduced flash:** the strobe becomes the 2 Hz breath; the glint is steady by nature; the lock transition eases over 150 ms.
- **Colour-only cues and colour vision:** the lock is shown by geometry (all facets equal) as well as tint; the glint is luminance, not hue.

## 7. Signature moments

**Limiter and shift.**
- (a) **Recommended: glint, then deploy lock.** At f ≈ 0.97 one facet family glints by itself (section 4); at the latch the sheet goes flat and turns one even tone (0.225 fill), rims take the shift colour steadily, and only the strip strobes.
- (b) **The brief's crossing sheet, labelled as drawn.** One steady specular band in the shift colour crosses the flat sail once, 400 ms, when the latch closes, never repeating (so it is not a flash). It is a drawn effect, not optics.
- (c) **Billow band.** At lock the sheet takes a slight cylindrical billow, so its normals vary across the span and the key light's highlight sits where n = h; lateral G slides the band. Real sails do billow under load (unconfirmed source; step 1 finds one); the billow needed to reach h's 25° tilt may be too much, so the board tries it.

**Gear change.**
- (a) **Recommended: true retraction.** The sail retracts with the falling rpm on the `ribbon` spring with feed-forward; because the fold has one degree of freedom, every facet turns together and the brightness pattern changes as one, which is the honest Miura motion.
- (b) **Graded geometry ripple.** Schenk and Guest show the unit-cell geometry can vary within a layer and still fold (Fig. 6 and 7, self-locking), so cells with smaller γ towards the centre would reach their limits at different points and the fold would run inward as a real ripple. Their transfer equation (eq. 20) is an image on the page and was not read: step 1 derives it from the SI before choosing this.
- (c) **The family flourish:** a shading pulse runs inward along the rims at 4000 px/s (TOKENS family flourish example), shading only.

**The sun-sensor meter (rank 4).** A real quadrant sensor sums its four photodiode outputs by rows and columns, differences them and divides by the total to get the Sun's angle (Cited, CRUQS, NTRS 20130014452). Idea: draw the four quadrants filled by the overlap of a G spot with each quadrant, so the meter shows the same difference-over-sum it measures. No glow (brief).

## 8. What it needs from the 4K library

- **Its kit (PR #18 branch, PREBUILD.md, read through the GitHub connector; no git):** one item, `brushed_film_hairline` (Blender tile): "optional facet sheen (use its normal); the fold is the dash's Miura-ori maths". `kits.rs` and any `assets/clusters/star_sail_origami/prebuild/manifest.json` on that branch were not opened; step 1 checks them.
- **Shared parts it can reuse:** `star_field_tile` (ComfyUI, Gt3RsApogee kit) as what the mirror facets reflect, if the board wants space in the reflection; `assets/glass/blue_noise_128.png` (main) to dither the dark facets on OLED black; the kit's `OpticalGlass` for the capsule (computed, not pre-built); the repo's Saira fonts.
- **Asset rule.** CLUSTER_PROMPT asks every dash for at least one bespoke ComfyUI and one bespoke Blender asset; the kit gives the Blender one.

LIBRARY GAP: crinkled aluminised polyimide film height map, seamless 4096², fine crinkle as seen on the IKAROS membrane, height only (the dash shades it as aluminium), for facet sheen under the Lambert fill; ComfyUI (SDXL), its own seed. Gt3RsApogee's `mli_foil_crinkle_height` is coarser blanket crinkle and gold-shaded, so it is not reused.
LIBRARY GAP: aluminium Fresnel table over cos θ (256 entries, CPU, exact) from measured optical constants, for the facets' specular and the glint; asset-forge `prebuild/liquid.rs` route, plus an aluminium entry in `docs/specs/optics.md` §3 (it has mercury only).

## 9. Departures and open questions for the board

1. **Catalog correction 1 (References line):** IKAROS was not Miura-folded; it was wrapped around the body and spin-deployed (section 1). The Miura reference is SFU's 2D Array (1995).
2. **Catalog correction 2 (Telemetry line):** "rpm / shift rpm → 0..90 deg" should read "rpm fraction → span (linear); θ = arccos(s / (tan γ √(1 − s²))), from 86.18° at the 180 px stack to 0° (flat) at the shift rpm". A linear angle makes the tach non-linear (section 4).
3. **Catalog maths row:** values correct (H 0.4330, S 0.8321, L 0.9014, ν −1.76047). Add that S and L are half the unit cell (2S × 2L), V = 0.5547, and 24 panels span 24 S.
4. **Light azimuth sign:** the brief and `data/design_tokens.json` write "135 + 25 gLat/1.5"; `common::VirtualLight` and optics.md §7 use −135° clockwise from 3 o'clock (upper left). Recommended: use the code; the lead checks the token text.
5. **Crossing specular sheet:** not physical on a flat sheet in an orthographic view (section 4); options in section 7.
6. **Capsule:** the brief's "alpha 44, 1 px rim" yields to the glass rule: alpha is computed (optics.md §8) and the rim is the Fresnel rise at the bevel. Material: fused silica (R₀ 0.0348) or sapphire (0.0770); Our reading favours fused silica for a spacecraft window (unconfirmed that real windows use it).
7. **Facet size a:** a = b gives a 66 to 131 px tall sheet; a larger a gives more depth (H = a sin θ sin γ) and stronger parallax. The board picks a and γ.
8. **Lock latch thresholds** (0.985 on, 0.95 off) are proposals.
9. **Boost crescent:** an instrument light under the capsule, not a change to the glass.
10. **Category proof:** three real depths (sail at 0 to H, bus gear, capsule in front), with parallax H sin δ that fades as the sail flattens; at deploy lock only the capsule and bus still show depth.

FINISHED DASH: none found; nothing here concerns a finished dash's hardware.

## 10. Sources

Benchmark and deployables
- ISAS, SFU: https://www.isas.jaxa.jp/en/missions/spacecraft/past/sfu.html
- Highlighting Japan, Origami Techniques Applied to Space Development (December 2021): https://www.gov-online.go.jp/eng/publicity/book/hlj/html/202112/202112_05_en.html
- Wikipedia, Miura fold (cites Miura 1985, ISAS Tech. Report 618): https://en.wikipedia.org/wiki/Miura_fold
- JPL, Solar Power, Origami-Style (14 August 2014): https://www.jpl.nasa.gov/news/solar-power-origami-style/
- Wikipedia, IKAROS: https://en.wikipedia.org/wiki/IKAROS
- JAXA press release, IKAROS separation camera (16 June 2010): https://global.jaxa.jp/press/2010/06/20100616_ikaros_e.html
- The Planetary Society, IKAROS DCAM2 photos (15 June 2010): https://www.planetary.org/articles/2552
- The Planetary Society, ACS3: https://www.planetary.org/space-missions/acs3
- NASA, ACS3 mission page: https://www.nasa.gov/mission/acs3/
- JPL Education, Space Origami: Make Your Own Starshade: https://www.jpl.nasa.gov/edu/resources/project/space-origami-make-your-own-starshade/
- NTRS 20040066101, gravity sag in aluminised Kapton sail membranes (AIAA 2004-1579): https://ntrs.nasa.gov/citations/20040066101
- NTRS 20130014452, CRUQS miniature fine sun sensor (NASA Tech Briefs, August 2013): https://ntrs.nasa.gov/citations/20130014452

Geometry
- M. Schenk, S. D. Guest, Geometry of Miura-folded metamaterials, PNAS 110(9), 3276-3281 (2013): https://pmc.ncbi.nlm.nih.gov/articles/PMC3587190/
- S. Li et al., On-demand realization of topological states using Miura-folded metamaterials (arXiv 2409.08064), eqs. 1 to 4 and the 2S, 2L basis: https://arxiv.org/html/2409.08064
- A. A. Evans, J. L. Silverberg, C. D. Santangelo, Lattice Mechanics of Origami Tessellations (opened, not used for numbers): https://ar5iv.labs.arxiv.org/html/1503.05756

Repo
- `program/phases/07-cluster-factory/CATALOG.md` (brief, category note, Apple Vision maths row, Flash and telemetry, glass rule), `CLUSTER_PROMPT.md` (the bar, asset rules), `docs/design/families/sci-fi.md`, `docs/design/TOKENS.md`, `data/design_tokens.json` (light, parallax, ribbon), `docs/specs/optics.md` §1, §3, §7, §8, `crates/fh6-clusters/src/common/mod.rs` (VirtualLight), `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-clusters/src/clusters/liquid_glass/RESEARCH.md` (WWDC25 A2, A7), sibling notes `geodesic_well`, `lightpainter`, `solaris_warp_core`, `aero_plasma_blade`; PR #18 `PREBUILD.md` on `claude/project-thread-ib67x9` via the GitHub connector.

Leads not opened: JAXA 2DSA results and photos; Miura 1985 report; Schenk and Guest SI (eq. 20, graded cells); an aluminium optical-constants table for the Fresnel gap; ACS3 and IKAROS sail coatings; WWDC25 session 219 directly (cited via the pilot note).

## 11. Ahead of the build (orch-apple-vision, 2026-12-01)

**Complete (2026-12-08).** Paused on 2026-12-01 under the pace rule; closed on 2026-12-08 by 11.8 (the JAXA 2DSA search, one more photo, the 1:1 look and "Our reading" of the surface, the wings decision and the board direction). What 11.8 could not close is carried forward in 11.7 with its owner. Done on 2026-12-01: facts and maths checked, eleven photos with SOURCES.md, the 5-golden inspection and the reuse gate.

Step 1 done ahead of the build thread by the Apple Vision orchestrator's research subagent. Same labels as above: **Cited** (page read on 2026-12-01, URL in the line), **Computed** (worked out with a small Node.js script in the session scratchpad, not in the repo; inputs shown), **Our reading** (a proposal, open to the direction check). Nothing was built, rendered or committed.

### 11.1 Facts checked, corrected or filled

**Maths: every number of section 4 re-derived, all hold (Computed, a = b = 1, γ = 60°).** At θ = 30°: H = 0.433013, S = 0.832050, L = 0.901388, V = 0.554700. ν_SL = −cos²θ tan²γ: −1.76047 at 40° (a numerical −d ln L / d ln S gives −1.76047 too), −2.25000 at 30°. Edge lengths |u| = b and |w| = a hold to 4.4e−16 over 0 to 90°. The inverse θ(s) = arccos(s / (tan γ √(1 − s²))) round-trips to 2.6e−13 rad. Facet shading at rest (azimuth −135°, elevation 40°), families (+,+), (+,−), (−,+), (−,−): θ 0° all 0.6428; 30° 0.1811 / 0.6318 / 0.4816 / 0.9323; 60° 0 / 0.2739 / 0.3689 / 0.9831; 86.18° 0 / 0 / 0.5178 / 0.6417. The catalog maths row and section 4 stand as written.

**Benchmark (Cited, re-checked).** SFU launched 18 March 1995 and was retrieved on STS-72 in January 1996; its 2D array was a Miura-folded planar structure deployed and stowed in orbit (Highlighting Japan, https://www.gov-online.go.jp/eng/publicity/book/hlj/html/202112/202112_05_en.html; JPL, https://www.jpl.nasa.gov/news/solar-power-origami-style/). The deployment year stays 1995 (JPL, ISAS); Wikipedia's 1996 is still unconfirmed against JAXA's 2DSA results, which no search result reproduced. **Correction to section 2:** no free-licence photo of the 2DSA unfolded exists on Commons; the NASA STS-72 photos (`ref_01`, `ref_02`) show the bus after the large arrays were jettisoned, so the fold's look comes from `ref_04` to `ref_06` (paper Miura sheets, crease pattern, folding animation) and the surface from `ref_08` (Our reading of the photos).

**Material (Cited and Our reading).** ACS3: launched 23 April 2024, about 80 m² when unfurled, booms of flexible polymer and carbon fibre, fully deployed by 29 August 2024 (NASA, https://www.nasa.gov/mission/acs3/). NEA Scout: an 86 m² aluminium-coated sail, secondary payload on Artemis I (16 November 2022); NASA never established contact after separation (JPL, https://www.jpl.nasa.gov/news/nasa-solar-sail-asteroid-mission-readies-for-launch-on-artemis-i; Space.com, https://space.com/artemis-1-cubesat-nea-scout-asteroid-silent). The ACS3 onboard frame (`ref_08`, NASA, public domain) is the best picture of a sail's surface: a finely crinkled mirror, **black where it reflects space, white where it reflects the Sun, with a hard edge between**. That confirms B8 and the facet idea: dark facets read as true black on the OLED, lit ones as bright film, nothing in between needs a tint. The exact coatings of IKAROS and ACS3 stay unconfirmed.

**Light azimuth (section 9 item 4): resolved.** `data/design_tokens.json` `light.azimuthDeg` now reads `"-135 + 25 * clamp(gLat / 1.5, -1, 1)"`, the same as `common::VirtualLight` (`crates/fh6-clusters/src/common/mod.rs`). Only the brief's Telemetry line still says 135; the build uses −135.

**Telemetry, field by field against `crates/fh6-core/src/telemetry.rs`, `fh6_kit::Signals` (`crates/fh6-kit/src/cluster.rs`) and `docs/TELEMETRY_USAGE_MATRIX.md` (Cited from the repo):**

| Brief input | Field(s) | Where the dash gets it | Matrix key | Status |
|---|---|---|---|---|
| sail span, strip | `current_engine_rpm`, `engine_idle_rpm`, `engine_max_rpm` | `Signals::rpm`, `idle_rpm`, `max_rpm`, `shift_rpm`, `shift_fraction` | `rpm`, `idle_rpm`, `max_rpm` | golden-verified |
| gear, speed | `gear`, `speed_ms` | `Signals::gear`, `speed` | `gear`, `speed` | golden-verified |
| light vector, sun-sensor spot | `acceleration_x`, `acceleration_z` | `Signals::g_lat`, `g_long`; `common::gball::felt_force` | `g_lat`, `g_long` | golden-verified |
| parallax tilt (pitch, roll) | `pitch`, `roll` | `input.telemetry` (not in `Signals`) | `orientation` | decoded, **not** among the fields `mock-udp` writes, so unverified until check C (AGENTS rule 1); fallback TOKENS `motion.springs.parallax` from felt G (verified), which section 5 already names |
| bus crescent | `boost_psi` | `input.telemetry` | `boost` | golden-verified |
| cell strip (optional) | `power_watts` | `input.telemetry` | `power` | golden-verified |
| edge steering (optional) | `steer` | `input.telemetry` | `steer` | golden-verified |
| dust pinholes (optional) | `smashable_vel_diff` | `input.telemetry` | not in the matrix key list read here | decoded, unverified; drop unless check C confirms it |

- **Matrix row today:** `StarSailOrigami` lists `rpm`, `max_rpm`, `gear`, `speed` (the scaffold). The build commit lists at least `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat`, `g_long`, `boost`, plus `orientation`, `power` and `steer` only if those parts ship.
- **Stand-ins (AGENTS rule 2).** None in the brief. Two derived values must be labelled as such: the EV fallback "power ÷ session peak power" (section 6, MODEL) and section 5 item 7's "session timer from the timestamp", which would show a number the game did not send as a lap: recommended now, **drop item 7** (lap progress has no driving job on this dash).
- **Costume check (catalog risk line, Gt3RsApogee's rule: every space part must do a driving job).** Sail = tach (rank 3). Bus capsule = gear lens (rank 1). Sun sensor = G meter (rank 4). Pods = shift strip. Crescent = boost. Optional cell strip = power. Dust pinholes and lap arc do no driving job: cut.

### 11.2 Photos fetched

Eleven image files in `D:\FH6\dashes\star_sail_origami\references\` with `SOURCES.md` (Commons page, author, licence from the Commons API, size, SHA-256).

| File | Shows | Licence |
|---|---|---|
| `ref_01_benchmark_sfu_retrieved_sts72.jpg` | SFU on the Shuttle arm, STS-72 | NASA, public domain |
| `ref_02_sfu_close_sts72.jpg` | SFU close view, STS-72 | NASA, public domain |
| `ref_03_sfu_museum_tokyo.jpg` | Recovered SFU in Tokyo: machined frame | Daderot, CC0 |
| `ref_04_miura_ori_tessellations.jpg` | Paper Miura sheets under one light: the four-family tone pattern | Origamicke, CC BY-SA 4.0 |
| `ref_05_miura_ori_crease_pattern.png` | Miura crease pattern | Dmcq, CC BY-SA 3.0 |
| `ref_06_miura_ori_folding.gif` | One-motion folding animation | MetaNest, CC BY-SA 3.0 |
| `ref_07_acs3_langley_deployment_test.jpg` | ACS3 ground deployment | NASA, public domain |
| `ref_08_acs3_onboard_sail_in_orbit.png` | ACS3 sail in orbit: crinkled mirror, black/white | NASA, public domain |
| `ref_09_nanosail_d_deployed.jpg` | NanoSail-D deployed (ground) | NASA/MSFC, public domain |
| `ref_10_nea_scout_concept.jpg` | NEA Scout bus and sail (concept) | NASA, public domain |
| `ref_11_ikaros_illustration.jpg` | IKAROS square membrane (illustration) | Mirecki, CC BY-SA 3.0 |

Not fetched: JAXA's 2DSA and IKAROS DCAM2 photos (JAXA copyright; the pages stay cited in sections 2 and 10).

### 11.3 5-golden benchmark inspection (`docs/DESIGN_BAR.md` §1)

Inspected `tests/golden/images/` `LiquidGlass_03_redline_strobe`, `PorscheAnalog_02_mid_cruise`, `Gt7HoodPro_hood_02_mid_cruise` at the size the viewer gave, and the composition notes of `BoschDdu` and `RetroCyber` from `docs/DESIGN_BAR.md` §1 and the sibling note `geodesic_well` §11.3 (same goldens). Findings and yes/no only.

- LiquidGlass: true-black field, one bright centred hero in a clear lens, everything else dimmer: yes, applies (bus capsule = the gear lens; sail facets capped at 35% luminance).
- LiquidGlass: the strip of discrete pods above, the hero below it: yes, applies (16-pod strip over the capsule).
- PorscheAnalog: rendered hardware depth with a lit focal hub: yes in spirit (the folded sheet's Lambert shading is the depth; the capsule is the lit hub); Blender hardware: no (no housing on this dash).
- BoschDdu: strict grid and tabular figures: yes (the Miura lattice is the grid; tabular speed).
- Gt7HoodPro: hood legibility from black keylines and no boxes, shift strip dark until it stages: yes (1 px dark keyline on gear and speed over lit facets; pods `inkGhost` until lit).
- RetroCyber: VFD cavity, scanlines, phosphor: no, does not apply (Sci-Fi family's FUI dialect, not VFD).
- Every golden shows a logo zone (`TJX`): yes, so this dash needs `common::label::logo_zone`.
- Detail at 1:1: NOT ASSESSED (the build thread's `visual-review` does it at the direction check).

### 11.4 Kit & Prebuild Reuse Gate (pre-Penpot)

- `KPR1`: yes. `assets/clusters/star_sail_origami/prebuild/manifest.json` lists one item, `brushed_film_hairline` (Blender swatch, 4096², seamless, + `_normal` + `_rmh`, MIT, master on Drive `star_sail_origami/prebuild/swatches/`); `PREBUILD.md` line 215; `tools/asset-forge/src/prebuild/kits.rs` line 788 (`mat::brushed(metal::ALUMINIUM)`). `tools/asset-forge/src/recipes/star_sail_origami.rs` is empty ("none yet"). The Drive master was not opened at 1:1.
- `KPR2`: yes. Facets → `Shape::Polygon` in the shape pass (`crates/fh6-kit/src/shape.rs` line 522, painter line 504), colour per facet from 48 CPU dot products (four normals per frame); rims → `Shape::Polyline`; capsule → `fh6_kit::OpticalGlass` (`paint.rs` line 587) on `common::glass_plate::squircle`; facet glint → `optics::ggx_specular` on the half vector; aluminium Fresnel → `optics::Conductor` (it has `mercury()`, `chromium()`, `grey(n, k)`, no aluminium); light → `common::VirtualLight`; springs → `anim::Spring` (`ribbon` with feed-forward, `fast`, `gBall`, `light`), `Hysteresis` for speed, `StrobeClock` through `ShiftLights`; legibility → `fh6_kit::pool` or `glass_plate::dimming_pad`; dark-facet dither → `assets/glass/blue_noise_128.png`. Not used on purpose: the mesh pass (`mesh.wgsl` shades "unlit or matcap", not Lambert from the one light, and 48 flat quads need no depth buffer); `perspective::Camera25` (the sail is seen orthographically; depth is the fold's own H); fluid, particles, noise, scrim.
- `KPR3`: yes. `common::ShiftLights::new(16)` with `shift::PodStyle`; `common::hero_gear::HeroGear`; `common::speed::TabularSpeed`; `common::label::{micro_label, metric, logo_zone}`; `common::gball::felt_force` (clamps at 1.65 g; the light clamps at 1.5 g in `VirtualLight`, fine); `common::glass_plate::{squircle, GlassPlate, dimming_pad, legibility_halo}`; `common::type_sets::SCI_FI`. `housing.rs`: no housing (frameless). `review.rs`: `ReviewState`, `STATES`, `sequence_frame`, `Driver`; `RACE_PAGE` / `LapTracker` not needed.
- `KPR4`: yes for the plan: no Blender or ComfyUI job is queued by this pass; the two LIBRARY GAPs of section 8 stand.
- `KPR5`: yes. Departures written down: the Miura solver and facet shading are dash-private (no kit equivalent), justified in section 4. Aluminium Fresnel: the kit's route is a new `Metal::Aluminium` table (measured n, k, e.g. Rakić 1995) in `optics.rs` plus `docs/specs/optics.md` §3, source first; until then `Conductor::grey(n, k)` at one quoted wavelength, labelled. That request goes to the coordinator (kit is shared).
- `KPR6`, `KPR7`, `KPR9`: NOT ASSESSED (closing checks; nothing built).
- `KPR8`: NOT ASSESSED at 1:1. Finding at sheet size (`prebuild/sheet.png`): `brushed_film_hairline` is a straight machined hairline, while the real sail (`ref_08`) is a random fine crinkle. Recommended: do not use it as the facet surface; the crinkle height map gap (section 8) is the right asset, and with no asset the facets stay flat Lambert plus GGX glint, which already reads.
- Finding: section 8's "Saira MSDF atlas" is on disk: `assets/fonts/saira`, `saira-condensed`, `chakra-petch`, `b612-mono` are all OFL and present.

### 11.5 Layout numbers for the board (Computed; Our reading for the choices)

Recommended change of the brief's geometry: **two wings, root at the capsule edges**, 12 panels each (still 24 across, 2 rows, 48 facets). The brief's centred 180 px stack would sit entirely behind a 300 px capsule at idle, so the idle tach would be invisible; two wings from the bus are also how SFU, NEA Scout and every array-on-a-bus spacecraft look. b = 51.0 px per facet side, γ = 60°, stack 7.5 px per panel.

| f (rpm fraction) | Wing span | Outer edge (cockpit, x from 1920) | θ | Depth H (a = 70) | Sheet height 2L (a = 70 / hood a = 56) |
|---|---|---|---|---|---|
| 0 | 90 | ±240 | 85.08° | 60.4 | 70.8 / 56.6 |
| 0.25 | 200 | ±350 | 78.48° | 59.4 | 74.1 / 59.3 |
| 0.50 | 310 | ±460 | 70.17° | 57.0 | 81.2 / 64.9 |
| 0.75 | 420 | ±570 | 56.99° | 50.8 | 96.2 / 77.0 |
| 0.90 | 486 | ±636 | 41.03° | 39.8 | 115.2 / 92.1 |
| 0.97 | 516.8 | ±666.8 | 24.46° | 25.1 | 130.7 / 104.6 |
| 0.985 (lock latch) | 523.4 | ±673.4 | 17.67° | 18.4 | 135.1 / 108.1 |
| 1 | 530 | ±680 | 0° | 0 | 140 / 112 |

Hood wings root at ±125 (250 px capsule) and reach ±655. Parallax at the idle depth H = 60.5: 1.06 px at 1°, 3.17 px at 3° tilt (H sin δ). Fill tones: 0.35 linear = `#A0A0A0` (cap), deploy-lock 0.225 = `#828282`, rims 70% white = `#FFFFFF` at alpha 179.

### 11.6 The build thread can skip

- Re-deriving section 4 (all numbers reproduced in 11.1); the section 4 test list stands.
- Fetching references (eleven images with licences on `D:`).
- The 5-golden inspection at composition level and the pre-Penpot reuse gate (11.3, 11.4).
- The light-azimuth question (tokens and code agree on −135°).
- Searching the kit and `common/` for the strip, gear, speed, glass capsule, light and springs (11.4 lists what to import).

### 11.7 Open

Status on 2026-12-08 (the 2026-12-01 items, each closed or carried forward):

1. Two wings from the capsule against one centred stack: **settled in 11.8.2, recommend two wings** (the lead still confirms; it changes the brief's text, not the maths row).
2. `orientation` (pitch, roll) unverified until check C: **carried forward to the build thread** (needs the real game); the parallax ships on felt G until then (11.8.4).
3. Aluminium optical constants for the glint (`Metal::Aluminium`): **carried forward to the coordinator** (the kit's material table is shared code); until then `Conductor::grey(n, k)` at one quoted wavelength, labelled.
4. Capsule glass: **settled as a recommendation in 11.8.4**: the kit's default sapphire (n_d 1.768), because its rim shows on OLED black; fused silica (section 9 item 6) stays an option for the board to try.
5. Type: **settled as a recommendation in 11.8.4**: Saira for gear and speed as the brief says, Chakra Petch 500 for labels.
6. Section 5 items 6 and 7 (dust pinholes, lap arc): cut as costume (11.1); unchanged.
7. SFU 2DSA deployment year and photos: **partly closed in 11.8.1**. The year stays unconfirmed (1995 or 1996); the JAXA 2DSA page itself could not be opened from here (archive.org is not reachable), so reading it is **carried forward to the build thread** with the two archived URLs in 11.8.1. No free-licence photo of the 2D array exists.
8. 1:1 look at the photos: **done for `ref_04`, `ref_08`, `ref_12` in 11.8.3.** Board direction: **written in 11.8.4 as a text direction; the Penpot board itself is built by the build thread**. 1:1 look at the `brushed_film_hairline` master and at the goldens: **carried forward to the build thread's `visual-review` (the master is on Drive and was not opened here)**.
9. New, **carried forward to the build thread**: the crinkle height map (LIBRARY GAP, section 8) is only worth making if the board keeps the sparse sparkle of 11.8.3; with no map the facets stay flat Lambert plus the GGX glint.

### 11.8 Closing pass (2026-12-08)

Labels as above. No GPU, no cargo; one image downloaded, nothing committed.

**11.8.1 JAXA 2D Array (SFU 2DSA): what the public pages say.**
- The ISAS SFU page names "2DSA (Two Dimensional Solar Array Experiments)" in its payload and results lists, gives launch on 18 March 1995, and has no 2DSA date, result or photo (Cited, https://www.isas.jaxa.jp/en/missions/spacecraft/past/sfu.html, read 2026-12-08). On that page the solar-array paddles' stowing failed during the 1996 retrieval (no stowing-verification signal; stowing abandoned); that is the paddles, not the 2D array (Our reading of the text).
- Wikipedia says the 2D Array "was launched as a small module inside of the SFU" and was deployed to show that large structures could be built in space; it gives no deployment date there, while its Miura-fold page says "The 1996 [Space Flyer Unit] deployed the 2D Array from a Miura folded configuration" (Cited, https://en.wikipedia.org/wiki/Space_Flyer_Unit and https://en.wikipedia.org/wiki/Miura_fold). The 1996 there is therefore the SFU's mission year, not a dated deployment: **the 2DSA deployment year stays unconfirmed**; the safe wording in the dash's docs is "flown on the Space Flyer Unit (launched 1995, retrieved January 1996)".
- Purpose (Cited, Space Solar Power Review 7(1), 1988, https://ssi.org/wp-content/fbs/ssisp_v07n01_1988/80): to verify "the effectiveness of tension-stabilized large planar space structures in space", for solar arrays, solar sails and reflectors; a 2-D deployable array opens in two directions at once. A search summary of another page describes a roughly 10 m diamond-shaped membrane folded Miura-ori; that page was not opened, so the size is **unconfirmed**.
- The primary JAXA page is cited by Wikipedia as `http://www.isas.jaxa.jp/e/enterp/missions/complate/sfu/2dsa.shtml`, archived at `https://web.archive.org/web/20070731062113/http://www.isas.jaxa.jp/e/enterp/missions/complate/sfu/2dsa.shtml` and `https://web.archive.org/web/20051125174630/http://www.isas.jaxa.jp/e/enterp/missions/complate/sfu/2dsa.shtml`. This session's fetch tool refused archive.org, so neither was read: **carried forward to a build-thread session that can open them** (date, size, results).
- Photos: the Commons category Space Flyer Unit lists 11 files and none shows the 2D array (Cited, Commons API listing, 2026-12-08). One new image saved: `ref_12_sfu_approach_sts72.jpg` (NASA STS072-720-042, public domain, https://commons.wikimedia.org/wiki/File:STS072-720-042.jpg; fetched 1920x1154 from the 2466x1482 original; SHA-256 `0dcd44773f695daf37c0d67b1addd999e1e2722fb72e4727b2f803de2ad5fb17`). `SOURCES.md` was not edited by this pass; add this row there. Two images of the three allowed were not needed.

**11.8.2 The board's open choice: two wings or one centred stack. Recommendation: two wings.**
- Computed, capsule 270 px and the 1360 px stack of the brief: a centred stack hides under the capsule until its span passes 270 px, i.e. f below 0.076 (180 + 1180 f = 270), and 270/1360 = 19.9% of the full sheet is behind the capsule at every rpm. The wings (11.5) keep the whole sheet visible from f = 0.
- Computed, the legibility cost of the stack: 24 lit facets of up to 0.35 luminance sit directly behind the gear numeral at all times; with wings the field behind the gear is pure OLED black, so the gear's contrast is the numeral against black (the blur gate asks 7:1 for the gear). Our reading.
- The wings are how the benchmark reads: SFU in `ref_12` has two long arrays out of a central bus (Our reading of the photo); a sail rooted at a bus is the one thing a viewer recognises in a thumbnail.
- The wings give the tach a zero at the capsule rim and growth outward to both sides; one value is shown twice, mirrored, as one object (it is one rev display, mirrored, not two readings; if the lead counts it as two, drop the left wing and keep one: the maths is unchanged).
- Cost of the wings: the brief's text changes (a split sheet), and the sheet is 12 panels a side, 48 facets in all (unchanged), rooted at the bus axle `capsule radius + 15 px` (cockpit ±150, hood ±125).

**11.8.3 Our reading of the surface (1:1 look at `ref_04`, `ref_08`, `ref_12`, Read tool at the file size).**
- `ref_08` (ACS3 in orbit): the film is a mirror with fine, random, irregular crinkle whose ridges run in streaks along the rows. Where it mirrors space it is black with scattered pinpoint glints; where it mirrors the lit bay it is clipped white and streaky; the border between the two is hard, with almost no grey between. So: **black where it reflects space, specular and streaked where it reflects the light.**
- `ref_04` (paper Miura sheets, one key light): each facet is a clean flat tile of one tone, edges and ridges crisp and straight, soft grey gradient only from room light; four tones recur (white, light grey, mid grey, near black). This is the Lambert look the maths gives, without any texture inside a facet.
- `ref_12` (SFU approaching): a gold bus with silver panels, two long dark-red arrays of fine pleat ribs, on pure black. Our reading: nothing in it asks for gold; the sail stays neutral silver film (Gt3RsApogee owns gold).
- **Our reading for the dash:** each facet is one flat Lambert tone; the dark families go to true black (`#000000`, not a dark grey) when n·l is 0; film character comes from a sparse sparkle (a few 1 to 2 px glints in the dark facets, thresholded from `blue_noise_128`) and the GGX glint of section 4, never a texture across a lit facet. A crinkle map is optional polish (11.7 item 9).

**11.8.4 Board direction (absolute 4K px; Our reading, every number open to the direction check).**

Shared. One cross-shaped silhouette, centred on the anchor: a horizontal pleated sheet through the middle, a clear glass capsule at its axle, a shift cue above and a speed chip below, so it does not use the skeleton "speed left, gear centre, figures right, picture below" of `ArNavWayfinder`, `GeodesicWell` and `Lightpainter`, and it differs from `TreadSeismograph` (gear and speed as margin stamps either side of four converging ground traces): here gear and speed are on the vertical axis, the picture is the horizontal band behind the gear, and nothing converges. Frameless, no housing, procedural.

Cockpit (envelope 1440x560 from (1200, 1515), anchor (1920, 1835)):
- Capsule: clear optical glass, a 270 px squircle, centre (1920, 1835), x 1785 to 2055, y 1700 to 1970. Kit `OpticalGlass`, sapphire, no frost, no tint, no painted rim; the rim is the Fresnel rise at the bevel; a dome over the gear (about 1.15 times).
- Wings: b = 51 px, γ = 60°, 12 panels a side, a = 70 px, rooted at x = 1920 ± 150, centre line y = 1835 (sheet y 1800 to 1870 at idle, 1765 to 1905 flat). Wing span W = 90 + 440 f per side, f = (rpm − idle) / (shift − idle), on the `ribbon` spring with feed-forward. Outer edges (Computed, 11.5): 1680 and 2160 at f = 0, 1240 and 2600 at f = 1 (40 px inside the envelope on each side).
- Fold angle from rpm: the span is the linear quantity. Per panel S = W / 12, s = S / b, θ = arccos(s / (tan 60° · √(1 − s²))): 85.08° at f = 0, 70.17° at 0.5, 41.03° at 0.9, 24.46° at 0.97, 0° (flat) at 1. The tach is linear in span because θ is the inverse, never the input.
- Facets: E = E₀ max(0, n·l), n from the four-family formula of section 4 (flip ρ for the screen's y-down axis), l = (−0.54168, −0.54168, 0.64279) at rest (azimuth −135° + 25° clamp(g_lat / 1.5, −1, 1), elevation 40°). Fill = 0.35 E/E₀ in linear light, neutral film tone: at most `#A0A0A0`, `#000000` for a facet with n·l ≤ 0, deploy lock `#828282`. Edges: 1 px dark keyline `#000000` at alpha 230 on lit facets.
- Depths (parallax proof, Computed: shift = depth × sin δ, 3° tilt = 0.0523 per px of depth): sail plane z = 0 (ridges stand up to 60 px, valleys at 0), gear numeral z = 90 px in front (4.7 px shift at 3°), capsule glass front z = 120 px (6.3 px), speed chip z = 140 px (7.3 px). The shift comes from `orientation` when check C passes, else from felt G on `motion.springs.parallax` (verified); a lateral-G pair of renders shows capsule, numeral and chip sliding against the sail, which is the category's proof. The sail also gains depth as the fold changes (ridges 60.4 px at idle, 0 at lock), so the parallax fades with the sail flattening; at the lock only the capsule, numeral and chip carry depth.
- Gear (rank 1): Saira 600, cap height 170 px (font about 243 px), centred (1920, 1835), `#FFFFFF`, drawn under the glass so the dome magnifies it to about 195 px (inside the tokens' 0.35 to 0.55 of cluster height: 196 to 308 at 560, to be checked at the board). R, N, 1 to 10, 11+ as the number.
- Speed (rank 2): Saira 300, cap height 72 px (0.42 of the gear, inside 0.4 to 0.56; font about 103 px), tabular, 0.6 hysteresis, `#FFFFFF`, on a small clear-glass chip (an ornament in the visionOS sense, its own depth) 220 x 100, x 1810 to 2030, y 1975 to 2075, with the unit as a Chakra Petch 500 label, cap 18 px, `#008875`. The chip touches the envelope's lower edge.
- Rev (rank 3, the only rev display): the wings. Under the sail a hairline scale: ticks at equal spans (linear), 1 px `#7C7C7C` (relative luminance 0.20), the shift tick `#E02784`; no numbers on the scale.
- Shift and limiter cue (not a second rev display): 16 pods, 36 px tall, 36 wide, 10 apart (726 px wide), x 1557 to 2283, y 1630 to 1666. Unlit pods are `#595959` hairline cells so the strip keeps its form on black. They light outside-in only over the last 20% of span (f 0.80 to 1.0, one pod per 1.25% of f), with 120 rpm off hysteresis. Limiter: the pods strobe 10 Hz at 50% duty (2 Hz breath with reduced flash), `#FF2E97`.
- Glint and deploy lock: at f about 0.97 the (−,−) family glints by itself (section 4); at the latch (f at or above 0.985 on, below 0.95 off, held θ = 0) the whole sail goes flat and takes one even tone (`#828282`), the two outer edges take `#FF2E97` steadily (1 px, alpha 179; this is the sail's only emissive part besides the leading lit facet), and only the pods strobe. The lock is geometric (all facets equal) as well as tinted.
- Gear change: the numeral follows TOKENS (old to 0.92 and out in 50 ms, new from 1.12 with a 24 px slide on `fast`, one-frame 60% rim flash); the sail retracts with the rpm; a rim shading pulse runs inward at 4000 px/s. Shading only.
- Sun-sensor G meter (rank 4): a 76 px quadrant ring at x 2085 to 2161, y 1985 to 2061 (right of the chip), four quadrant fills by difference over sum, spot at the felt G with a 500 ms trail, static ring `#008875`, no glow. The logo zone (`common::label::logo_zone`) is the mirror square at x 1679 to 1755, y 1985 to 2061, on no working element.
- Boost: an instrument light under the capsule from `boost`, clipped to the capsule's lower rim, `#00F5D4` at the live level (live, not static).

Hood (envelope 1760x400 from (1040, 1540), anchor (1920, 1760)): same cross at smaller size.
- Capsule 220 px, centre (1920, 1760), x 1810 to 2030, y 1650 to 1870; wings a = 56 px, root x = 1920 ± 125, centre y = 1760 (sheet y 1704 to 1816 flat), outer edges 1795 and 2045 at f = 0, 1265 and 2575 at f = 1 (envelope 1040 to 2800; there is room for b = 51 as is).
- Gear Saira 600, cap 120 (font about 171, about 138 under the dome), speed Saira 300, cap 48 on a chip 190 x 64, x 1825 to 2015, y 1876 to 1940 (on the envelope's lower edge); pods 36 px at y 1590 to 1626, same x range; G meter and logo zone 64 px squares flanking the chip at x 2030 to 2094 and 1746 to 1810, y 1876 to 1940.
- Hood legibility: black keyline on gear and speed (`type.keyline`: inner 8, outer 24, alpha 230 for the gear), facets already black or at most `#A0A0A0`; a bright bonnet needs the daylight check at the board. Parallax is the same, with depth and tilt unchanged.

Colours (Sci-Fi palette, `data/design_tokens.json`): primary `#00F5D4` (live rim and boost light), secondary `#FEE440` (not used on this dash, kept free so the sail stays silver, never gold), accent and shift `#FF2E97`. Static parts are held to relative luminance 0.20 or less (Computed with sRGB to linear): `#00F5D4` is 0.70, so its static form is `#008875` (0.189, 4.8:1 on black); `#FF2E97` is 0.254, so its static tick is `#E02784` (0.190); neutral hairlines `#7C7C7C` (0.20) and unlit pods `#595959` (0.10). The numerals and the lit facets are live pixels, not static parts.

Type (OFL, from `assets/fonts`): Saira 600 gear, Saira 300 speed, Chakra Petch 500 for labels; live readouts are at least 26 px (speed font about 103 px, label cap 18 px is a static label, 17.7 px or more); nothing below `type.scale.nano`.

Risks the board checks: (1) the 16-pod strip may be read as a second rev display; it lights only over the last 20% and is a shift cue, and the category rule is one rev display; (2) the 10 Hz strobe is the tokens' value and above 3 Hz, so the flash audit (WCAG 2.3.1) must pass on the pod area, or the pods fall back to the 2 Hz breath; (3) the gear cap 170 is just under the tokens' lower 196 before the dome (about 195 after), to be measured on the render; (4) 40 px envelope margin on each side leaves the wings little room for the OLED care orbit; the build thread checks the orbit against the envelope (cockpit) before fixing b.

**11.8.5 Board round 1 (orch-apple-vision, 2026-12-08).** Drawn from 11.8.4 and imported to Penpot (ids in README.md). Departures, Our reading: the cross sits 20 px above the anchor in the cockpit (12 px in the hood) so the speed chip clears the capsule by 15 px and the envelope's lower edge by 10 px; the chip is 296 x 100 (hood 220 x 64) with 26 px corners, and the unit label sits beside the right-aligned tabular digits inside it; the G meter and logo squares moved out to x 2090 and 1674 (hood 2046 and 1730). Correction to 11.8.4 (Computed): the hood wings' outer edges at f = 0 are 1705 and 2135 (root ± 90); 1795 and 2045 are the roots. The projected sheet height is 2L + V, not 2L (the zig-zag offset V = b / √D adds 25.5 px flat and 50.4 px at idle), so the flat cockpit sheet spans 165.5 px. Sparkle is drawn only in dark facets wider than 16 px (at idle the facets are 7.5 px slivers and the sparkle read as dust). `ref_12` now has its row in `SOURCES.md`.
