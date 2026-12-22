# HANDOVER: Dash · BugattiTourbillon (catalog row 9)

Build #25 · Hypercar · target `recreation` · Classic Analog family · cockpit view only. Thread "Build BugattiTourbillon dash" (orch-hypercar brief #25), branch `claude/admiring-cray-fd889f`, draft PR #135. The six-lead review panel is orch-hypercar's to run (brief #25: "Never start the six-lead panel"); this handover is the draft it reviews.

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
