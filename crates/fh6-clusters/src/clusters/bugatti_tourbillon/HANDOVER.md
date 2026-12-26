# HANDOVER: Dash · BugattiTourbillon (catalog row 9)

Build #25 · Hypercar · target `recreation` · Classic Analog family · cockpit view only. Current branch `claude/dash-bugatti-tourbillon-film`. PR #135 is retained for history. The six-lead review panel is orch-hypercar's to run (brief #25: "Never start the six-lead panel"); this handover is the draft it reviews.

## Current status on 23 December

The original 5K Blender set is the visual reference (see SKILLS.md). The new branch starts at `b8fcd1c7` and brings over the Tourbillon work from `71d5306c`, including the switch for its outside frame. Only aluminium is wired to live readings. The earlier lighting options for plate 24 remain in the historical branch. None are used by this recipe. The old goldens and review pictures for `388a01f1` do not establish a pass. See TASK.md for the next comparisons and reviews.

## Frozen expectations (fh6-visual-review step 1)

Written on 2026-12-16 at 10:47 UTC, before this round's renders (board v2.7, plate v3, preview-export of that head) were opened. Later answers never edit this section; a changed tolerance is logged under it with its reason.

### Rank order
1. The shift rubies (seven in gold chatons on the rev ring's chapter, from the car's shift rpm to its limiter), and the gear: a small white letter at the left of the window (cap 15, the real car's size, TJX's 1:1 rule).
2. The speed: the window's three digits (cap 37, leading zeros dimmed), and the long speed hand on the outer MPH scale.
3. The rev hand on the inner rev ring, with the red inlay from shift to limiter.
4. The secondary visual: the right power pair, the left clover (tyre temperatures, boost, fuel), the gear train behind the face.
5. The housing, bezels, plate, engravings and labels.

Known departure from the family's gear-first rule, frozen here so it is not discovered later: the gear is smaller than the family's ≥ 40 px (V8) because the real window's gear letter is small and TJX asked for 1:1 on 2026-12-16 ("dont drift from the real one needs 1:1"). The rubies carry the shift.

### Feature inventory of the real display, with tolerances (RESEARCH.md §1.1 and §11.2, references 02, 11 and 12)
| # | Feature | Reference value | Tolerance |
|---|---|---|---|
| F1 | Number and layout of dials | three: large centre, a satellite each side about two thirds of its radius, set lower | count exact; satellite radius 0.60 to 0.72 of the centre's; satellites' centres below the centre dial's |
| F2 | Centre hands | two concentric white batons with lume and a short tail on a polished hub; speed hand longer, reaching the speed numerals; rev hand to the inner ring; speed hand's boss on top | both white (no coloured tip); speed tip beyond the rev ring; order as reference 02 |
| F3 | Speed scale (MPH plate, ref 12) | 0 to 360 mph, numerals every 30 (13), ticks every 10, upright, about 262° from about −131° | numerals 13 exact, ticks 37 exact; sweep 262° ± 4°; start −131° ± 3° |
| F4 | Speed unit on the dial | printed small beside the 0 | between 0 and the first numeral, smaller than the numerals |
| F5 | Rev scale | inner ring, numerals 1 to 10, 270° from −135°, `TOURS MINUTE X1000` | 270° ± 3°; label present; the scale's top follows the car (CATALOG "Rev scales follow the car"), so 10 for the board car |
| F6 | Red zone | a short red arc on the rev ring's edge near the top of the scale, red `10`; no red on the speed scale | red only on the rev ring; the arc follows the car's shift rpm to limiter (RL15, a logged departure) |
| F7 | Window | dark D-shaped lens at 6 o'clock under the rev ring: gear letter small at the left, speed large and centred with leading zeros, unit small below | position and order exact; speed digits white; leading zeros dimmer than lit digits |
| F8 | Centre skeleton | four-arm X bridge, polished centre block, wheels with ruby jewels between the arms, EB cut-out at 9 o'clock | X bridge and four jewels present; the logo zone at 9 o'clock |
| F9 | Left satellite | three small dials in a clover inside one bezel: two-hand temperature dial (50/90/130, mirrored), charge, fuel (0 to 1, red low end) | three sub-dials, four hands; mapped to tyre temps, boost and fuel (logged departure) |
| F10 | Right satellite | two hands on one centre: V16 power 0 to 1001 outer (corrected from 1000 on 2026-12-22, reference 02), EV 0 to 10 ×100 inner | two hands, two scales; mapped to power and torque (logged departure) |
| F11 | Case | one sculpted aluminium housing, polished edges, brushed flats; two triangular openings above the satellites, two below the centre dial; a polished bezel per dial; sapphire crystal | openings present (4); one housing; no extra backing panel |
| F12 | Colours | black faces, charcoal chapter ring, darker rev ring, white numerals and hands, red only hot and low, pink-red rubies, silver aluminium | `probe` hue for numerals neutral (white, saturation under 0.10); red only in F6 and F9 low ends; rubies pink-red |
| F13 | Typeface | DIN-like condensed grotesque, upright; window digits tall and rounded | follows `input.fonts.display` / the family's `dial` face |
| F14 | Shift lights | none on the real car | the seven rubies are a logged departure (RESEARCH.md §11.v, the golden rule) |

### Key frames
- Sequence (`fh6_clusters::review::sequence_frame`): idle 0-9 (start-up settle), pull in 3rd 10-29, data at the limiter from frame 29 or 30, strobe 30-41 (only the rubies strobe; the inlay stays steady), upshift to 4th 42-44 (the rubies go dark below the shift's hysteresis on frame 42 or 43; the rev hand drops), pull in 4th 45-59.
- States: `01_idle` all rubies smoked, inlay at rest level; `02_mid_cruise` rest or build-up per its rpm; `03_redline_strobe` limiter; `04_drift_braking` with the light key swung by lateral G.
- Blur levels: the tokens' blur gate (960x540, sigma 1.5) and `glance`'s squint view; the blind read at the tool's size.

### TJX's rejection patterns, to check against named crops
- (a) Looks nothing like the real car's display; drifts from the real one (TJX 2026-12-16: "dont drift from the real one needs 1:1 we do mph"); a km/h scale converted to mph instead of the real MPH plate.
- (b) Faint textures on vector shapes; materials that show only at 2x.
- (c) One slab with blobs stuck on, or a backing panel the real display does not have.
- (d) Flat modern widgets instead of the "2027 future" bar.
- (e) Glass: not applicable as a glass dash; the crystal must not tint or frost the face.
- (f) The rev limiter stuck on as dots instead of built into the form (TJX 2026-12-09 on AmgOneF1: "it should be built into the aesthetic instead of just dots").
- (g) A recreation that copies the house style over the real look (TJX on AmgOneF1, 2026-11-29: "nothing like the real life version").

### Tolerance changes logged after freezing
- 2026-12-16 11:05, board v2.8 (orch-hypercar's gate pre-walk, Lead · Design R0 ruling 2): F2 measured on reference 02. The real speed hand reaches the speed scale (about 0.84 R; the checker's protractor reads r 168 of 200), so the hand is 0.84 R, not 0.74 R. The rev hand stays at 0.60 R.
- 2026-12-16, board v2.8 (ruling 1, reference 04): F8. The fourth ruby sits at 9 o'clock at 0.42 R in its own setting. The logo zone (44 px, the emblem) is beside it, with no recess or rim. In Name mode the driver's name is engraved on the 1 / 250 plate.
- 2026-12-16, board v2.8 (ruling 3, replaced later that day by ruling A: static numerals at or under 0.75): every static print is at or under 0.20 luminance, the speed numerals included (OLED care, "not a departure"). F12's "white numerals" therefore read as a light grey print at 0.19, at 2.5:1 or more at the glance.
- 2026-12-16 11:39, board v2.8a (Lead · Design R0 on v2.8, RL13): key frames 30 to 41. Only the last rubies flash, as many as fit in 40 px (four at the board car). The first three hold lit, and the inlay is steady. The 05/05b diff box is at most 42 px (21x35 on the board).
- F11: the sapphire crystal is not drawn. Over still dials it would add only static reflections, which the plate's cap would have to absorb, and the real crystal reads as no glass in references 02, 04 and 07. This is a departure reported to the panel (RESEARCH.md §11.5).
- 2026-12-16 12:40, board v2.8b r3 (Lead · Design 12:30): F8. The logo zone is 28 x 44 px at (-63, -76), clear of the turning train. Art wider than 1.75:1 (Porsche's 8:1 wordmark), or a brand with no art, is engraved on the 1 / 250 plate. The movement sprites sit at the board's train level, at or under 0.20 (glints at or under 0.35).
- 2026-12-16 13:15, board v2.9 / v2.9a, the realism rework. TJX asked "do you think realistic ?" and then said "if you pause everything until this is finished ... then you will render and do it"; in Lead · Design's chat TJX added "it looks like it misses alot of materials also". These changes follow:
  - TJX on the 0.20 cap, word for word (this dash's chat, 2026-12-16 12:48 UTC). The chat had asked: "Should this dash ignore the 0.20 cap and copy the real car's bright aluminium and white numerals?" TJX pasted that answer back between these words: "if you pause everything until this is finished" and "then you will render and do it". Earlier the same day: "yoo nice dont drift from the real one needs 1:1 we do mph". TJX never named the cap; the dash, Lead · Design and the Project Lead read this as a yes to the question.
  - On this dash the real car's bright aluminium and white numerals replace the 0.20 static cap (V11, OOP5, RL18 as frozen). Lead · Design's R0 terms apply instead: the static lit median at or under 0.30, the numerals a constant at or under 0.75, and highlights through a knee to 0.75. OLED care is the app's orbit and idle dim.
  - The rev instrument is the real dial's red zone (the golden rule); the ruby row (the frozen "seven shift rubies") is removed.
  - The window is the real D-shaped lens with no accent rim. RL20 is now the gear turning red from the shift.
  - The movement's train and bridges are bright steel with dark bridge faces; the frozen "movement at or under 0.20" is replaced by bridge faces at or under 0.12.
- 2026-12-16 16:45 to 17:25, board v2.9c (Lead · Design's R0 PASS and code PASS): the rev ring carries the revs as heat-tempered steel with a crisp end, the four rubies light one by one into the shift, and on the limiter the whole ring stands steady red while only the last 28 px of its line flash. The current car's logo stands under the speed, the driver's name takes its place in Name mode, and a square badge has a slot at the right. The key frames read accordingly: 30 to 41 flash the line's tip only.
- 2026-12-22, board v2.9d (orch-hypercar's gate of 2026-12-16 and its row of 2026-12-22 13:14; Lead · Design's four answers of 2026-12-22):
  - F2: the speed hand is 0.84 R, the power hand 0.92 R, the torque hand lies under the power hand, and every hand has its open slot.
  - F3: measured again on reference 02 (orch-hypercar, 14:43): one step of 50 km/h is 24.67°, so the scale sweeps 270° from −135°, like the revs, and its first and last figure stand 3.5° inside their ticks. The frozen 262° ± 4° from −131° ± 3° had been read from the figures.
  - F5: the white line runs from 0 to the rev hand; figures the hand has passed stand at 0.75, the others at 0.45 (0.30 was too dark, Lead · Design at R0, 14:30).
  - F6: the red line starts at the car's live shift rpm and ends with the scale, as the real one does; the flash marks the live limiter (RL15 as a logged departure, RESEARCH.md §11.w).
  - F7: the gear stays white at the shift and on the limiter, as on the car, in place of RL20's red one (Lead · Design at R0: in red it fell from 4.9:1 to 2.0:1). The three speed digits stand as close as the car's, and the leading zeros have the car's pale blue at the same brightness.
  - F8: the movement as counted on references 02, 09 and 11: two hub wheels, one per hand, each against one side wheel at 32 to 30; no wheel at 3 o'clock; the EB monogram at 9 o'clock is the movement's own and not the logo zone; two long arms that swing with their hands.
  - F9: the three small dials are brushed in a sunray (the frosted paint of 2026-12-16 is withdrawn). The left dial has the car's three raised plates and its seventh screw, and the figures are 15% larger.
  - F10: 1001 at the end of the power scale; wheels with 52 teeth under the right dial's cross; all small ticks of a scale alike, as on the car.
  - F11: the lower openings have no pin and no small block (Lead · Design at R0); the housing under the window is one arch, highest in its middle.
  - F2, F9: the hands of the three small dials are 5 px longer, 47.7 px from their pivot to the tip like the four on reference 02 (17:05 UTC).
  - F5, key frame 27: on the first shift frame the white line goes to full white and 8 px wide, and the flashing piece lies in the same band (Lead · Design, 17:44 UTC).
  - F8, all key frames: the centre dial's side wheels cast their shade on the long arms behind them (orch-hypercar, 17:42 UTC; on all seven boards since 18:14).
  - Key frames: the top gear has no build-up and no shift, but shows the limiter (RL17 as changed on 2026-12-22); while the engine bounces off its limiter only the tip changes (RL13's note).

- 2026-12-22 and 23, the film's hardware (TJX, 19:52 UTC, and the Project Lead's order of 20:01; the values are in RESEARCH.md §12):
  - F2: the film's hands: speed 0.80 R, revs 0.575 R, power 0.80 and torque 0.56 of their dial. The speed hand still lies on top and ends beyond the rev ring.
  - F5: the light from 0 to the hand is the ring's own polished lip at four times its metal's light, not a drawn line. At the shift it is still the full white ring of 8 px.
  - F8: the film's movement: 40 teeth on the hands' arbor, 30 under each ruby, no arms, no levers, no EB monogram. The wheels at 12 and 6 o'clock turn with the revs, those at 3 and 9 with the speed. The right dial has four wheels of 18 teeth.
  - F9: the small dials are matt black paint again, as in the film.
  - F11: the outside frame is on by default and can be switched off in the OSD (TJX, 22:05 UTC). Each dial then stands in its own rim, at the same size and place. The gaps in the casting are black.
  - The realism is measured against the film at the dash's own size, no longer against photo 02: metal at 0.20 or less for 95% of it, 0.35 at most.

## Direction check

The first build's render was posted in this chat on 2026-12-16 (board v2.7, plate v3). TJX answered it there, so TJX's words decided, and the direction changed twice. Each answer and what was done:

| TJX, word for word | What was done |
|---|---|
| "yoo nice dont drift from the real one needs 1:1 we do mph" (2026-12-16, on the first code render) | The real MPH plate in place of a scale converted from km/h, the real window, white hands (board v2.7) |
| "do you think realistic ?" (2026-12-16); the answer was "No, not yet". Then: "if you pause everything until this is finished ... then you will render and do it" | The realism rework, boards v2.9 to v2.9c: the real car's bright aluminium and white numerals, and the real red zone in place of the row of seven rubies |
| "it looks like it misses alot of materials also" (2026-12-16, in Lead · Design's chat) | Brushed and polished aluminium, black lacquer, turned rings, milled walls, all from Blender, laid beside photo 02 at 1:1 |
| "your missing fdepth, materials, cluster accuracy", "its close but as you see bevels ,issing, inside bevels, depth and complexcity, accuracy", "also cutouts are off", "how theyre milled, on bevels / depth there , location" (2026-12-16) | Photo 02 traced at 5x: hull, four openings, rev ring, window and left carrier drawn again (`MEASURED.md`) |
| "dont forget alot of the text is just been slapped on not careflly placed and like all our dashes we have the current cars logo somewhere" (2026-12-16) | Every label measured on photo 02; the current car's logo in the window's bottom row |
| "also the red jewels dont look exact. not only that but i think we can now add out own unique 100x better than the original spin on things whilst tightening everything" (2026-12-16) | Rubies in their settings, traced; the rev ring that takes the colours of tempered steel behind the hand |
| "if anythinng is every embossed or woven make sure to do that or imprinted instead of the crafted by TJX etx as white text" (2026-12-16) | 1/250, CRAFTED and BY TJX are cut into the metal in Blender, 99 – ∞ stands raised |
| "the dashes looked so much more realistic than what we did or atleast the bugatti" (2026-12-21, on the film's stills) | Board v2.9d and plate rounds 21 to 24: the light solved from photo 02, the movement counted and traced, real holes with the movement below them |

Decision at the check: go with changes. All changes above are done; the last ones are in plate round 24. The review lines marked DC were walked on that build and are walked again on the final render below.

## Changes from the real display and from the brief

The full list with the reason for each is the table in `RESEARCH.md` §11.w. The ones a driver sees:

- Revs: the ring's steel takes heat colours behind the hand, the rubies light one by one into the shift, and on the limiter the ring stands red while the last 28 px of its red line flash. The real car has none of the three. The red line itself, the white line and the lit figures are the car's.
- The left dial's first small dial shows tyre temperatures, its second the boost. The car shows oil and coolant temperature and the battery's charge there, which Forza does not send. The right dial shows power and torque where the car shows the power of its engine and of its motors.
- The window's bottom row carries the current car's logo or the driver's name; the real window has none.
- CRAFTED and BY TJX stand on the left dial.
- The hardware is the one of TJX's film of this dash, not the car's part by part: its wheels, its hands, its lamps, its dark exposure. RESEARCH.md §12 lists each difference from the car and from the film.
- The outside frame can be switched off.
- Against the brief: the gear is small, white and steady, as on the car, and not the family's 40 px red cue; a new gear stands in its place at once instead of sliding in.

## Shared places touched

- `tools/asset-forge/src/hero/bpy.rs` and `mod.rs`: four new, optional keys. A scene that does not set them keeps its JSON, its script and its picture.
  - `fan`: a turned metal's own share by place, in equal steps clockwise from 12 o'clock.
  - `polar` with `polar_at`: the same by angle and by distance round any point, on every finish.
  - `rays` with `rays_at`: a straight-brushed picture bent round the part's middle, so its lines run from the hub outwards.
  - `Scene::eye`: leans each flat face's shading to where the driver's eye would see it, under a parallel camera.
  Each is an option in `OPTIONS`: its code reaches the Blender script only for a scene that names it, so no other dash's plate renders again.
- `crates/fh6-clusters/src/housing.rs`: this dash in the list of those that have their outside frame on by default. `crates/fh6-clusters/src/binnacle.rs` with its table in `docs/design/SCRIM_FIT.md`: this dash's row (its own case, or its three rims with the frame off).
- `docs/TELEMETRY_USAGE_MATRIX.md`: this dash's row. `docs/design/families/classic-analog.md`: this dash's line on its rev device (RL21).
- **Files of other Hypercar dashes come along.** This chat started on 2026-12-15 from orch-hypercar's preparation branch (`claude/orch-hypercar-aefcbe`), so the branch also carries its research pages, first recipes and first plates for KoenigseggGyro, PaganiHorologerie, T50Floodlit, RattrapanteSector and BionicSpaceframe, and the category's `AGENTS.md` and `SKILLS.md`. This chat changed none of them. Taking them out would delete them from the branches that share that history, so they stay.

## Requests for shared code

- **A sharper picture paint** (Lead · Design, 2026-12-22, 17:44, point 3; row at the coordinator 17:56): `sample_image_paint` in `crates/fh6-kit/src/shaders/shape.wgsl` blends two reduction steps, so a 1024 px logo drawn 103 px wide is softer than on the board (steepest edge 93 levels per pixel against 165). Wish: an optional step bias on `ImagePaint`, default 0, that `logo::draw` can pass on.
- **Small letters keep a pale film.** The letter atlas has an em of 64 px and a distance range of 4 texels, so below about 8 px of type the range is under half a pixel and every glyph's square stays faintly lit. Wish: treat the end of the range as fully outside in `K_GLYPH`. This dash draws no type under 8.2 px.

- An emblem-only dial picture for Toyota in the logo library: the 4 px "TOYOTA" line of the present one cannot be read in a small zone (Lead · Design, 2026-12-16).
- The seam repaint of `texture::make_tile` left hatching in every tile since 2026-11-27. This dash no longer uses one: its ComfyUI picture is made with `texture::make_patch`, which has no seam step.

## Known limits, for the reader of this handover

- **At the OSD's 70% size the four smallest labels are hard to read:** BOOST BAR, CARBURANT, NM X100 and HP stand 5 to 6 px high there. No reading is lost: each stands beside a scale whose figures stay readable.
- **Two plates are loaded, with the frame and without,** so the switch shows at once: about 51 MB of video memory for the second one, with its reduction steps. Cut to the drawn part (2020 x 1062 of 2880 x 1120) both would take about a third less.

## TJX does not accept the hardware of `388a01f1` (2026-12-22)

TJX, 2026-12-22, 19:52 UTC, after the live bench on the screen, to the Project Lead, word for word: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners". TJX, 2026-12-21, on the film's renders: "it looks insane realistic compared to what you did".

- The target is TJX's film, not the photo of the real car: `D:\SimDash-Tourbillon-v004-Q01\PM\material-pairs\cc15r\arch-r98\al-0900.png`, at the dash's own size on the screen.
- The still plate, the hands, the hub, the stones and their red light come out of the film's own scene. The order, with a picture of both side by side: `D:\FH6\dashes\bugatti_tourbillon\look\tjx_2026-12-22\ORDER.md`.
- Data, layout, figures, marks, motion, limiter and timing stay.
- The first proof is one sheet, plate and hands beside the film, before any code. TJX sees it before the dash goes on. No panel runs on this head.

## Checklist, walked before the panel

Walked on `388a01f1`, before the verdict above. What it says about figures, marks, limiter, shift, motion and data stands. Every yes about the rendered hardware (the metal, the hands, the stones, the wheels, their light and shadow, the brightness) is withdrawn and is walked again on the new hardware.

Walked on head `20687e48`, whose pictures come from the `preview-export` built from it (SHA256 `a753c089dc686367120cbaabaa7bbcd6bb1e57e788f90d587c7e117c41d0e4b9`). The list is `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`'s. "Evidence" names files in `D:\FH6\dashes\bugatti_tourbillon\review\code_20687e48\` unless a path is given.

**A. Hard rules**
1. yes. No button code in the dash; a search of its five files for `0x1000` to `0x8000`, `0xF000` and `button` finds nothing.
2. yes. No stub. Tyre temperatures and fuel are not in the golden packets: they are read from the packet and named in `mod.rs` and `spec.md`, and their hands rest on the stops when the game sends nothing. Torque is worked out from power and revs, both covered.
3. yes. No `unwrap`, `expect`, `panic!` or `unsafe` outside the tests; clippy denies the first three.
4. yes. The search finds `Box::new` in the constructor and `format!` and `tracing::warn!` in the asset loader, which runs once. `warm_frames_do_not_allocate` passes.
5. yes, the limit is 0.5 ms. Card alone, release build of `20687e48` (P0, 1,410 MHz): 0.167 ms at rest, 0.259 to 0.267 ms in the other five states, sequence p50 0.264 and p99 0.268 ms; the dark setting 0.168 to 0.268 ms. The build of `8e40932a`, two rounds earlier, took 0.148 at rest and 0.233 to 0.241.
6. **OPEN:** the live bench runs on the head with the new hardware. The run of 2026-12-22, 19:50, does not count: its first part was cut off after 32 of 60 seconds.
7. yes. Speed, revs and gear use the kit's springs from the tokens; the dash adds none of its own.
8. yes. The dash draws only when the app calls it.
9. yes. The branch adds no file of another language; the Blender code is the shared Rust string.
10. yes. Every commit of the branch is TJX's, none carries a trailer; a search of the branch's own diff for the name, the user folder and the e-mail finds nothing.
11. yes. Nothing was copied.
12. yes. No dependency was added.
13. **OPEN:** GitHub's run on the final head. `388a01f1` had both runs green (check 51140949687, goldens 51141037993).

**B. Rendering laws**
14. yes. The dash draws through the kit only: the plate and sprites are straight-alpha PNGs that the kit premultiplies once.
15. yes. The dial maths clamps its divisors (`RevScale::for_limiter`, `torque_is_derived_and_never_divides_by_zero`); G5 passes without a repair.
16. yes. `art.rs` loads once; each part has a drawn fallback (the procedural housing in `draw_plate`, the procedural wheels), and `dash_gates` draws the dash without assets.
17. yes. All live text is the kit's; the speed is tabular (cell 0.60 em), the numerals follow `input.fonts.display`.
18. yes. `stretch` counts 0 px outside the envelope at idle and on the limiter; the frame's corners are off.
19. yes. The four goldens of 2026-11-30 still showed the placeholder. The new ones were drawn from this head on lavapipe in WSL (Mesa 26.0.8, llvmpipe 256 bits); a second run passed without a rewrite and gave the same four SHA256. GitHub's golden run 51141037993 builds the head `388a01f1` itself and is green: 392 pictures, four change with this branch, all four in git as they are drawn.
20. yes. Ink, warnings and the shift colour come from the palette. The dash's own constants are the car's printed colours (its red, the blue charge marks, the tempering colours of steel), which no token has.
21. yes. The shine of the metal is baked by Blender with the measured metals; nothing here bends or splits light.

**C. Design**
22. **no, a logged departure.** The gear is small and white beside the speed, as on the car (TJX, 2026-12-16: "yoo nice dont drift from the real one needs 1:1 we do mph"), so it ranks under the speed. The rest of the order holds in every state: the rev ring with its rubies, the speed, the scales, the small dials, the frame.
23. yes for gear, speed and shift lights, **no for the revs within 0.3k**. Packet 840932: all four right in 8 of 8. Packet 519307: gear 28 of 28, speed in all 25 that have one in the key, shift 9 of 9, limiter 7 of 7, 82 to 84% of the shift 8 of 8 as mid or rising; the revs 20 of 28. In 7 of the 8 misses the hand stands on the very figure it points at, as the car's does. Lead · Design (2026-12-22, 17:44): the figures stay at 0.45 and the term falls. The read of this head (packet 735144, 32 pictures, ten with the hand on a figure): gear 32 of 32, speed 29 of 29, every state right, the revs 30 of 32. The figures are those of the packet before, so the better count is not a gain of the dash.
24. yes. Cockpit only, as the catalog lists. The dash covers x 1419 to 2422 and y 1527 to 2051 of the frame, inside the envelope of 1200 to 2640 and 1515 to 2075.
25. yes. `RESEARCH.md` sections 1 to 3 and 11.1 name the car's cluster and its sources; section 11.w lists each departure with its reason.
26. yes. The real display has one housing, so the dash has it: a frame with four holes. Nothing stands behind it, and the black shows between the parts of the movement. Each zone is in the table at the top of `mod.rs`.
27. yes. Plate, covers, wheels, arms and hands are Blender renders (FG1 to FG12 below); the brushing of the right dial's cross is ComfyUI's.
28. yes, with TJX's exception for the static light (line 63). The flashing piece shows in `sequence/` from frame 28 to 41 and the new gear on 42. The stones are dark until the build-up. The dash has no race or lap panel.
29. yes. The colours of ink, shift and warnings, the fonts and the logo come from the frame's input. Every board and render shows the car's logo or TJX. One brand mark is drawn on purpose: the EB monogram, a part of the car's own movement (Lead · Design, 2026-12-22: "The EB monogram stays: yes.").

**D. Workflow and assets**
30. yes. Research, then the board on Penpot, then the brushing in ComfyUI, then Blender. Each later change was drawn on the board first; the last ones are board v2.9d and plate round 24.
31. yes. Page `07 · BugattiTourbillon` (`1f56c9c2-6544-80e9-8009-07e252a738b7`), row "v2.9d final": 01 rest `128a5a12-73eb-809c-8009-22f3bd6c10f7`, 02 mid cruise `…-22f3c10cdba3`, 03 build-up `…-22f3c608f74a`, 04 shift `…-22f3cdc7de35`, 05 limiter lit `…-22f3d0b7e208`, 05b limiter dark `…-22f3d387411f`, 06 drift `…-22f3c93da43b`; the same IDs are in `README.md`.
32. yes. Blender: the plate, two covers and every sprite. ComfyUI: `bugatti_tourbillon_brushing` (seed 25122), seen on the right dial's cross. Rows with recipe, seed, licence and master are in `ASSETS.md`.
33. yes. Masters at twice to four times the drawn size are in `D:\FH6\dashes\bugatti_tourbillon\masters\` (list below), the runtime files in git. `HISTORY.md` and `TASK.md` are current.
34. yes. Every render went through `gpu-lock`; none ran on a cloud lane.
35. yes. Below, with TJX's words.
36. yes. `mockups/BugattiTourbillon/index.html`, written by `preview-export` from this head.
37. **OPEN:** the live bench runs on the head with the new hardware. The sequence has no stall and no spike; its digits hold still on the limiter.
38. yes.
39. yes. Below.
40. **OPEN:** no panel on `388a01f1` (Project Lead, 2026-12-22, 19:55). It runs once on the head with the new hardware.

**E. Visual quality bar and reuse**
41. yes. KPR1 to KPR9 under Review findings.
42. yes. AHP1 to AHP12 under Review findings; AHP6 and AHP7 do not apply.
43. yes, but for OOP5 (line 63); OOP4 and OOP6 do not apply. OOP1 to OOP11 under Review findings.
44. yes, but for DGM1, DGM2 and the revs in DGM3, all three logged. DGM1 to DGM15 under Review findings.
45. yes. Asset check, `D:\FH6\orchestrators\tools\asset-checks\bugatti_tourbillon.md`: Check 6 (2026-12-22 14:36 UTC) passes `arm_left`, `arm_right`, `wheel_centre`, `wheel_hub`, `wheel_right` with their blurred pictures, `hub_cap`, `hand_rpm`, `hand_speed`, `hand_power`, `hand_torque` and `hand_sub`; Check 7 (16:42 UTC) passes `plate_cockpit`, `bridge`, `bridge_right` and the ComfyUI brushing.

**F. Rev-limiter law**
Golden rule: yes. The real dial's own red line and steel ring carry the revs. No light, strip or pod was added: the four rubies are the movement's own.
46. RL1 yes. The steel ring between the two scales carries all four stages.
47. RL2 yes. `rl2_every_rev_element_changes_on_the_same_frame`.
48. RL3 yes. `rl3_ruby.png`: a lit stone has a hot core that falls off to its edge and throws its light over the cock and the window's rim; beside it the car's stone.
49. RL4 yes. `every_picture_is_a_different_still`; `1_centre_vs_photo.png` and `4_face_light.png` show them side by side.
50. RL5 yes. The flash audit of `held_sequence` 12 to 41 (revs trembling by 30 rpm) finds no flashing light: it lists the tip of the rev hand with the end of the line under it, the right dial's torque hand and wheels, the boost hand and single teeth (tallest 17 px). A car with its limiter at 5,500 shows 51 px there: its torque hand sweeps once (Lead · Design, 2026-12-22, 18:20: "The 5,500 car's torque hand: yes, the one sweep passes").
51. RL6 yes. `rl6_the_limiter_implies_the_shift_at_every_osd_shift_point`.
52. RL7 yes. `rl7_two_seconds_past_the_shift_never_shows_the_limiter`.
53. RL8 yes. `zone.rs` reads `Signals` and the tokens' `revStages`; the dash has no limiter or shift constant.
54. RL9 yes. The shift look stands on frame 27 of `sequence/`, the first past the shift point; the flash on frame 28, the first on the limiter, and it starts lit. Neither fades in.
55. RL10 yes. `steps_and_the_shift_hold_for_the_tokens_hysteresis`, `the_hysteresis_is_pinned_to_the_tokens_120_rpm`; in the sequence the look is gone on frame 43, the frame the revs fall under the limit.
56. RL11 yes. `glance` over the ring and its opening: 4.5:1 on frame 26, the last before the shift, and 7.5:1 on frame 27 (bright level 0.252 and 0.453). Light of the whole crop: 50.6k before the shift, 52.7k at the shift, 50.3k on the limiter lit, 50.1k dark. The flashing piece reads 5.0 to 6.2:1 against its ground and 4.6:1 against itself dark.
57. RL12 yes. At the shift the thin line closes to a full white ring, 8 px wide and 196 px across, 2.0:1 above the frame before it at the glance size (Lead · Design, 2026-12-22, 18:39). The read of this head (packet 735144, 32 pictures): shift 8 of 8, limiter 8 of 8, the four frames just before the shift all rising. The reader went by the stones and named the white ring only on the dimmed faces, though it is as white in all eight pictures; Lead · Design leaves it as it is (19:04).
58. RL13 yes. The piece runs at 10 Hz (3 frames on, 3 off) and is lit on its first frame: 28 px of the line, 8 px wide, white over dark steel, never red. Changed box: 41 px in the review run, 33 in the held limiter, 37 and 39 in the bounces of 3 and 5%. Over 42 px only where a hand sweeps once and nothing comes back, passed by Lead · Design: the bounce of 8% with 52 and top gear's whole phase with 57 (39 in its last 21 frames). The worst 10-degree field of all fifteen audits holds 3,429 of the 21,526 px² allowed. In red: nothing in the review run and the held limiter; in the bounces of 3, 5 and 8% the hand moves over the end of the red ring and 369, 629 and 1,022 px of it flicker, under 5% of what is allowed. The rubies, the ring and the gear stay steady.
59. RL14 yes. `rl14_reduced_flash_breathes_at_2_hz_and_never_goes_dark`; the bounces of 3 and 5% in this style show 30 and 39 px.
60. RL15 **no, a dated exception.** The red line starts at the live shift rpm and passes the live limiter, but it runs on to the last figure, as on photo 02. The flashing piece ends at the live limiter. `the_red_zone_follows_the_live_limiter_at_every_car`. Lead · Design, 2026-12-22 16:38: "the red line past the limiter: yes, it stands".
61. RL16 yes. The same test at 11 limiters from 4,500 to 39,500: figures at least 18 px apart; `5_other_cars.png` shows a car of 5,500 and one of 15,000. An electric car (Rimac Nevera, 3625) was drawn too: in the review stills it changes only the logo, because the stills' telemetry stays the petrol review car's. What an electric car brings is covered elsewhere: high motor speed by the 15,000 set, one gear by the top-gear set, revs standing at zero by gate G5 (each packet value once at zero; there is no picture of that). The dash asks nowhere whether a car is electric.
62. RL17 yes. `rl17_the_top_gear_shows_the_limiter_and_nothing_before_it`.
63. RL18 **no, the cap is not kept on this dash.** The chat had asked on 2026-12-16: "Should this dash ignore the 0.20 cap and copy the real car's bright aluminium and white numerals?" TJX pasted the question back between "if you pause everything until this is finished" and "then you will render and do it" and never named the cap; this chat, Lead · Design and the Project Lead read that as a yes (the log above). In its place: base at or under 0.30, prints and highlights at or under 0.75, and the Face light's Dim and Dark (`4_face_light.png`; median of the lit pixels and 95th percentile: Real 0.082 and 0.650, Dim 0.052 and 0.380, Dark 0.033 and 0.226). The printed red line also brightens from the first stage on, not only from the third.
64. RL19 yes. `8_colour_vision.png`: without any colour the shift is a closed white ring; the limiter is the same dial without it, with a white piece that goes on and off; the build-up is how far the ring has turned and how many stones are lit.
65. RL20 **no, a logged departure.** The gear stays white and steady at the shift and on the limiter, as on the car (Lead · Design, 2026-12-22: "The figure stays white at the shift and on the limiter, as on the car").
66. RL21 yes. `RESEARCH.md` section 11.w with TJX's words; `docs/design/families/classic-analog.md` changed in the same branch.
67. RL22 yes. `held_sequence/` holds the shift and the limiter; the low-rev (5,500) and the high-rev car (15,000) have full sequences too.

## Visual review

The lines of `fh6-visual-review`, on the same render. Evidence as above.

**A. Process**
- V1 yes. The frozen expectations stand at the top of this file, written before the first render was opened; each later change is logged under them with who decided it.
- V2 **no, and it cannot be done afterwards.** No cold description of mine exists from the direction check: TJX answered the first render in the chat within minutes, and TJX's words became the direction. The cold readers' descriptions stand in for it (packets 2918 to 2922, 840932, 519307 and 735144).
- V3 yes. One fresh reader for each packet, once: `review\code24\blind_read_840932.md`, `review\code27\blind_read_519307.md` and, for this head, `review\panel\blind_735144_answer.md` with its score beside it. Each remark has its answer there.

**B. Glance and legibility**
- V4 **no, as on the car.** The reader noticed the centre dial with its long hand first, the speed second, the frame third; the ring with its rubies is the shift light and a part of that dial. The small gear is the car's (line 22).
- V5 yes for gear, speed, rev zone and shift lights in all three packets, **no for the revs within 0.3k** (20 of 28 in packet 519307, 30 of 32 in packet 735144; closing line 23).
- V6 **no for the gear and for small print, a logged departure.** `glance`, worst of five states: gear 4.4:1 (asked 7), speed 6.3 (asked 4.5), speed scale 3.6, CHARGE 2.5, torque figures 1.5 to 2.0, TOURS MINUTE 1.6. The gear is as small as on the car; the rest are prints for a longer look.
- V7 yes. `10_glance_and_squint.png` and `seven_points.png`: at rest a grey ring, in the build-up a ring that takes colour, at the shift a white ring, on the limiter a red one with a white piece that comes and goes.
- V8 **no for the gear's size, a logged departure.** The gear is 19 px high and the speed 31, as on the car; the skill asks 40 px for the gear. The white ring that closes at the shift is 196 px across. Every stroke that carries information is over 1 px.
- V9 yes. No digit is marked on the flash maps of the limiter hold; the speed holds by the kit's rule.

**C. Hierarchy and colour**
- V10 **no, as on the car.** The labels go first, and the ring at the shift and on the limiter, the speed and the hands stay to the last. But the frame does not fade before them: it is the car's bright aluminium (line 63), and the small gear goes before the speed (line 22).
- V11 **no, the cap is not kept on this dash** (line 63): the static 95th percentile is 0.67, almost all of it the frame; the live parts reach 0.84, and the static parts are dimmer than the live ones: yes.
- V12 yes. Red is the red line, the limiter, the tyres' hot end and the last quarter of the fuel, as printed on the car. Every state reads by shape, length or place in all four views (`8_colour_vision.png`).

**D. The real display and the board**
- V13 not blind. The reader of 840932 named the car from its dials, its frame and its French words, but the project page it loads names the dash.
- V14 yes. `MEASURED.md` puts photo 02 and ours side by side for every line; what differs on purpose is in the log above.
- V15 yes. Laid out "the same" as photo 02 by the cold reader in both orders; `ref_coarse.png` and `ref_coarse_swapped.png`.
- V16 yes. `9_board_and_code.png`: every part stands in the same place at the same size; the code adds the turning movement, the hands' shadows and the light of the revs. The logo row shows the car's logo, TJX, or both (`7_logo_and_name.png`), readable at 1:1; the logo is softer than on the board, a kit wish (below).

**E. Materials, light and glass**
- V17 yes. Brushed aluminium frame, black lacquer rings, turned steel, satin steel cross, white-filled steel hands, ruby stones; one key light from the upper left on all of them.
- V18 yes. The checks of `materials.md` that apply (machined, brushed and turned metal, lacquer, stones) are answered by FG1 to FG12 below.
- V19 NOT ASSESSED: the dash has no glass (RESEARCH.md, section 11.w: the cover glass is left out because none shows on photo 02).
- V20 yes. `stretch`: 0 px outside the envelope at idle and on the limiter; corners off.

**F. Motion**
- V21 yes. The shift look stands on frame 27 of `sequence/`, the first past the shift point; the flash on frame 28, the first on the limiter, and it starts lit. Neither fades in. The hands never pass the data (`a_centre_hand_never_passes_the_data`); `motion` finds no stall.
- V22 yes for the limiter hold. The review run's area 2 is the piece (16 x 23 px, 3 on / 3 off). The other areas are the right dial's two hands and the teeth of its wheels, which follow power and torque; none is a light.
- V23 yes. The new gear stands in its place on frame 42, the first after the data changes; no frame is blank or doubled (`gear_40_47.png`).
- V24 yes. `motion`: no stall and no spike in `sequence/`; in `held_sequence/` no stall and two spikes, on frames 43 and 73, where the upshift lets the shift look and the limiter look go.

**G. Regressions**
- V25 yes. The first code render of 2026-12-16 against this one is the pair below: its main failure, TJX's "it looks like it misses alot of materials also", is gone, and nothing it did better is lost.
- V26 yes. The old goldens showed the placeholder, so every difference is meant. Each new one was opened and laid beside the card's picture; the test draws no logo for any dash.

What this review cannot show is what the skill's section 8 lists: refraction of the game (no glass here), slow flashing inside 12 frames (the held sequences of 27 to 30 frames cover it), and the panel's brightness.

## Before and after pair

- Before: `D:\FH6\dashes\bugatti_tourbillon\renders\2026-12-16_code_r1\` (the first code render, board v2.7).
- After: `D:\FH6\dashes\bugatti_tourbillon\renders\code_20687e48\`.
- Side by side: `docs/handover-shots/cluster-bugatti_tourbillon-before-after.png`.

## Assets and masters

Runtime pictures: `assets/clusters/bugatti_tourbillon/`, one row each in its `ASSETS.md`. Masters (16-bit, twice to four times the drawn size): `D:\FH6\dashes\bugatti_tourbillon\masters\`.

| Master | What | PASS |
|---|---|---|
| `hero_bugatti_plate_cockpit\beauty_0..2.png` | the plate, 2880 x 1120 | Check 7, 2026-12-22 16:42 |
| `hero_bugatti_bridge\`, `hero_bugatti_bridge_right\` | the metal over the moving parts | Check 7 |
| `hero_bugatti_arm_left\`, `hero_bugatti_arm_right\` | the two long arms | Check 6, 2026-12-22 14:36 |
| `hero_bugatti_wheel_centre\`, `hero_bugatti_wheel_hub\`, `hero_bugatti_wheel_right\` | the wheels, 30, 32 and 52 teeth | Check 6 |
| `hero_bugatti_hub_cap\`, `hero_bugatti_hand_rpm\`, `hero_bugatti_hand_speed\`, `hero_bugatti_hand_power\`, `hero_bugatti_hand_torque\`, `hero_bugatti_hand_sub\` | the collar and the hands | Check 6 |
| `comfyui\bugatti_tourbillon_brushing.png` | the brushing of the right dial's cross, 4096 px, seed 25122 | Check 7, for this cross only |

`asset-forge gate --level recreation` on the 45 runtime pictures lets 13 through and marks 32. What it marks was looked at by Asset check and passed: the hands' white filling, which the tool takes for metal (median 0.31 to 0.69, brightest 0.82; at least two thirds of it is one even white, as on the car), the right long arm and the right dial's wheels, thin steel at 0.31 to 0.39, no brighter in place than on photo 02, and small flat areas of 3 to 8% on the tabs, the arms and the cross.

The masters `bugatti_tourbillon_obsidian`, `_glacier_ice` and `_sub_grain` carry the damage of the old seam step. Nothing uses them; the first two are remade for the later skins.

## Review findings

One pass each on the final render; answers are yes, no or NOT ASSESSED with the evidence.

**Reuse gate (KPR)**
- KPR1 yes. The prebuild folder and its manifest are read in `RESEARCH.md` §8 and §11.5; nothing of it is used and it stays in the shared library.
- KPR2 yes, KPR3 yes. The table in §11.5, brought up to the final code on 2026-12-22.
- KPR4 yes. The whole movement is one recipe on the hero library.
- KPR5 yes. The four new options of the hero library and why no existing finish could do it: §11.5, last row.
- KPR6 yes. Every picture has a drawn fallback; `dash_gates` draws the dash without its assets.
- KPR7 yes for the code and the recipe. The old prebuild files are unused; they are the shared library's.
- KPR8 yes. Asset check, Checks 6 and 7, at 1:1.
- KPR9 yes. The brushing's prompt names the metal and its lines only; the 1024 px base and the 4096 px picture were looked at 1:1 (no figures, no ghosts).

**The real car (AHP)**
- AHP1 yes. `RESEARCH.md` §11.1 and §11.4.
- AHP2 yes for the layout: a cold reader called ours and photo 02 the same in both orders. The maker was named, but not blind (V13).
- AHP3 yes. `MEASURED.md` lists every radius, angle and length on photo 02 and ours; the 0 and the last rev figure stand on the car's steel tabs, a figure cut into a tab is filled black.
- AHP4 yes. FG1 to FG12 below.
- AHP5 yes. Figures drawn at the car's caps and places (`MEASURED.md`); the speed on fixed cells.
- AHP6, AHP7 NOT ASSESSED: neither an AMG nor a retro dash.
- AHP8 yes. The car has no shift light. The build-up starts at 80 % of the shift point and the limiter shows only on the limiter.
- AHP9 yes. No race field on this dash; hands whose value is missing rest on their stop.
- AHP10 yes. The before and after pair above.
- AHP11 yes. Nothing outside the envelope; power reads to 1001 on a hand, no four-figure number is printed live; `every_brand_logo_is_as_large_as_the_board_allows` measures all 91 logos as the shared zone really draws them: a badge fills the board's 46 x 30 px; a wordmark is at most as wide as Porsche's (96 px) and 10.3 px high, with 4 px of air under the speed and 4.6 px before the lens's rim (the board's rule allowed 13 px of height, but no board showed one that tall, and it would leave 2 px under the speed). Until `388a01f1` the shared zone's padding was not counted and most marks were about a fifth smaller than on the board (Ferrari 37 x 8 px instead of 46 x 10); Porsche's is unchanged, byte for byte in 54 pictures. Sheet: `renders\P6_marks_five_cars.png`.
- AHP12 yes. `1_centre_vs_photo.png`, `2_pods_vs_photo.png` and `3_window_vs_photo.png` at 3x: hubs centred, one shadow direction, no light over a seam.

**Light on the OLED (OOP)**
- OOP1 yes. Dim prints and metal are scaled in light (`still`, `Color::intensity`), never by alpha.
- OOP2 yes. 0 px outside, corners off.
- OOP3 yes. Highlights are kneed to 0.75 in the recipe; brightest plate pixel 0.71.
- OOP4 NOT ASSESSED: no glass.
- OOP5 **no, the cap is not kept on this dash** (closing line 63).
- OOP6 NOT ASSESSED: cockpit only.
- OOP7 yes. No dark or pale ring at the plate's or a sprite's edge at 3x (sheets 1 to 3).
- OOP8 yes. The only glow is the red line's halo and the stones' own light, both live.
- OOP9 **OPEN**: it comes with line 6.
- OOP10 yes. A full tank's hand and print fall to 0.2 from 0.995 on (`FUEL_FULL`), so a tank that never drains does not stand bright.
- OOP11 yes. Nothing translucent is drawn over black; the dash has no optional housing (the frame is the car's own).

**Glance and motion (DGM)**
- DGM1 **no, as on the car** (V4): the dial with its hand first, the speed second.
- DGM2 **no for the gear** (V6, V8), yes for the speed.
- DGM3 yes but for the revs within 0.3k (closing line 23).
- DGM4 yes. Shift look on frame 27, flash on 28; hands trail by one frame at most and never pass the data.
- DGM5 yes. V23.
- DGM6 yes. The piece is 3 on / 3 off with no range, the worst field of the review run is 6% of what is allowed, 16% over all audits, and no digit is marked on any map. The revs' lights hold by the tokens' 120 rpm, the speed by the kit's rule.
- DGM7 yes. Nothing is made to flash between 3 and 6 Hz: the piece runs at 10 Hz and, with reduced flash, breathes at 2 Hz (`rl14_reduced_flash_breathes_at_2_hz_and_never_goes_dark`); the gear stays steady.
- DGM8 yes. Every state reads by shape, length or place in all four views (`8_colour_vision.png`).
- DGM9 yes. `motion`: no stall and no spike in `sequence/`; in `held_sequence/` no stall and two spikes, on frames 43 and 73, where the upshift lets the shift look and the limiter look go.
- DGM10 yes. The car's constants are measured on its photos; the tempering colours come from published steel temper charts (`RESEARCH.md`).
- DGM11 yes. Eleven limiters from 4,500 to 39,500 in the tests, hostile telemetry in `dash_gates`; §9 line 6 says how it differs from its siblings.
- DGM12 yes. The pictures are loaded once in `Art::load`; the dash has one view and no buffer that grows.
- DGM13 yes. The four goldens of 2026-11-30 still showed the placeholder. The new ones were drawn from this head on lavapipe in WSL (Mesa 26.0.8, llvmpipe 256 bits); a second run passed without a rewrite and gave the same four SHA256. GitHub's golden run 51141037993 builds the head `388a01f1` itself and is green: 392 pictures, four change with this branch, all four in git as they are drawn.
- DGM14 yes. A new gear stands in its place at once, so nothing can replay; the revs' lights are dark on the frame the shift look lets go; the window holds two characters.
- DGM15 yes for the progress pictures (40 posts today); the fluid charts are NOT ASSESSED: no fluid.

**Film bar (FG)**
FG1 yes, `plate24\FG1_film_photo_plate24.png`. FG2 yes. FG3 yes; black on purpose are the openings, the gaps of the movement and the window. FG4 yes on the shoulders (3.0 and 2.4 times, the photo 3.9 and 2.6), 6.8 and 5.3 on the lower corners (the photo 8.7 and 3.3). FG5 yes: the hands, the two side wheels and the fixed metal cast live shadows, and under the side wheels the arm is almost black, as on photo 02 (beside the teeth 68 of 255; Lead · Design and orch-hypercar, 2026-12-22, 18:39). FG6 yes. FG7 yes: the main dial's lip runs 6.4, 7.9 and 5.8 times on the three lights (the photo 8.0); the rev bezel is kept even on purpose, because the live white line lies on it. FG8 yes. FG9 yes: the lamps were solved from photo 02's own light. FG10 yes. FG11 yes. FG12 yes: the readers of both packets found their way round it at once; the revs' misses stand in closing line 23.

**Motion (IM)**
- IM1 yes. The motion table in `SKILLS.md`, each constant with its source or "our reading".
- IM2 yes. Wheels, arms and the ring's light take their hand's one angle of the frame.
- IM3 yes. While the revs stand at the limiter the hand rests at their peak; in a deeper bounce the hand follows and the wheels and the light rest at the peak.
- IM4 yes. Counted on the pictures: 30, 32 and 52 teeth, as in the code; `a_tooth_faces_a_gap_over_the_whole_scale_and_the_wheels_turn_against_each_other`.
- IM5 yes. `the_teeth_blur_before_they_would_seem_to_turn_back`.
- IM6 yes. The tips' circle of every wheel lies 0.00 px off its pivot on all three lights.
- IM7 yes. The rims are lit evenly all round (0.42 to 0.48 for the centre pair, 0.51 to 0.55 for the right one), so a turning wheel carries no highlight with it.
- IM8 yes. The hands' shadows, the side wheels' on the long arms and the fixed metal's on arms and wheels are drawn live; the plate is rendered without them.
- IM9 yes. A hand never passes the data nor its stop.
- IM10 yes. No start-up show; after a gap of 0.09 s the hands stand at the data (`RESUME_DT`).
- IM11 yes. `held_sequence/` 12 to 41: the rev hand's tip with the end of the line under it, the torque hand and the wheels of the right dial, the boost hand, single teeth. 45 to 71: the piece (16 x 23 px, 3 on / 3 off) and the same hands and wheels. Only the piece is a light.
- IM12 yes. `animating()` names every moving part; reduced flash swaps the flash for the 2 Hz breath.

**Design critique** (`design:design-critique`, once):
`20687e48`, on idle, cruise, held shift, held limiter, drift and the cockpit composite.
- First look (2 seconds): the centre dial with its long speed hand, then the speed in figures, then the frame. At the shift the white ring comes first, in the cockpit composite too. That is the order a driver needs: speed, and when to shift.
- Moderate, ruled: a hand covers the figure it points at (the speed hand the 120 at cruise, the rev hand the 7 in the drift), as on the car. The speed stands in figures in the window; the revs do not (closing line 23).
- Moderate, logged: the gear is 19 px high, as on the car.
- Minor: with cold tyres the two tyre hands lie on the 50 they point at. The dial is for a longer look, and 90 and 130 stay free. Next round.
- Minor: the logo is softer than the engraving round it. Kit wish.
- Consistent: one light on every metal; red only for the rev limit, hot tyres and low fuel; one figure face on all dials; the small labels in the car's own words.
- What works: the shift changes a shape and the light, not only a colour; the limiter turns the same ring red; the three dials read as one machined part.

**Accessibility** (`design:accessibility-review`, once):
`20687e48`. A read-only instrument: no keyboard, focus or touch lines apply. Contrast by light at full size (`contrast_full.py`, idle and cruise), WCAG 1.4.3 asks 4.5:1.
- Pass: speed 19.5, gear 14.4 to 19.5, mph 12.0, speed scale 9.9, boost scale 11, fuel scale 11, power scale 11, torque scale 8.2, CHARGE 7.8 to 8.2, NM X100 8.0 to 8.4, BOOST BAR 9.4, CARBURANT 9.7, the red 130 of the tyres 4.5 to 4.6, 99 - oo 5.4.
- Below 4.5, major by the letter: the rev figures. Ahead of the light 4.4, passed by it 2.7 to 3.9, the red last figure 1.4 to 1.5 by light alone (it stands out by its red). They are the car's own light prints on bright steel; ruled at this level by Lead · Design (closing line 23). The revs are also told by the hand's angle, by how far the colour has run round the ring, and the limit by the place of the red line.
- Below 4.5, minor: TOURS MINUTE X1000 at 4.0 to 4.1. A name plate that nobody reads while driving; as on the car.
- Colour alone (1.4.1): no. Shift = the whole ring closes in white; limiter = the same ring full and a piece of the line that goes on and off; low fuel and hot tyres = the hand stands in the red part of the scale.
- Three flashes (2.3.1): the only thing that flashes is one piece of the rev line, within 42 px; no red flash. "Reduced flash" turns it into a slow breath at 2 Hz, "Steady" stops it.
- Smallest type: 8.2 px on names only; every value a driver reads while driving is 19 px or higher, or the angle of a hand.

**Rust review** (by reading, on 53a8b9f1 and the changes since): no reachable panic, no allocation in the draw path, no `unsafe`; nothing left open.

## What sibling dashes must know

- The kit blends paint in light, a browser's SVG in screen values: a shade of 65% on the board is an alpha of 0.89 in the code. Measure one spot on both.
- A wheel's shadow alone hardly shows on dark steel; a soft shade under the whole wheel does.
- A light that must stand out at the shift is compared with the frame before it, not with rest.
- A side wheel that must stay centred is cut from its own recipe pass round its pivot; `IM6` measures it.
- `asset-forge`'s hero options `fan`, `polar`, `rays` and `Scene::eye` are free to use (Shared places touched).
