# HANDOVER: Dash · VernierLoupe (catalog row 31)

Draft, written as the thread works. Findings and yes/no answers only: no scores.

## Direction check

### Frozen expectations (written 2026-11-29 before the first render of the module was opened)
- **Rank order:** 1 the gear (Cyclops lens, centre bottom) and the 13 pods (top strip, dark until their stage); 2 the speed (left pill); 3 the rail fill and the loupe; 4 the vernier's lit line, the G-lens over the lattice, the rpm readout; 5 rail ticks and numerals, labels, the logo zone.
- **Benchmark features (Rolex Cyclops, RESEARCH.md §1, §11), with tolerance:**
  - B1/B3 a raised clear lens bubble over a flat print: the loupe reads as a separate round dome of clear glass over the rail (yes/no; no tint, no frost).
  - B2 magnification ×2.5 ± 0.1 at rest: magnified tick spacing = 2.5 × division within ±4% at the loupe's centre (cockpit 8700 rpm car: division 13.79 px, so 34.5 px ± 1.4).
  - B4 the same print at two sizes at once with a clean step at the lens edge: ticks outside the loupe at 1×, inside at ×2.5, lit in the primary colour inside only.
  - Bevel: a thin bright rim line from the studio, plus the ring-lamp circle inside each round rim (the dash's own light).
- **Layout (local px, cockpit):** pods y −296; rail y −214 from x −600 to 600; loupe R 64 centred 8 px below the rail at the rpm; gear lens r 180 at (0, 55); speed pill 400 × 150 at (−470, 55); G zone 380 × 150 at (470, 55), G-lens R 60; logo (−470, 195); rpm readout (470, 195). Each within ±4 px of the table.
- **Key frames:** shift point reached at sequence frame 29 or 30; strobe 30–41 on the pods only (3 frames on, 3 off at 60 fps); gear change at 42; the loupe swell visible over the last 300 rpm before the shift point; the whip smear only while the carriage moves fast (frames 42–46), sharp again after.
- **TJX's rejection patterns to check:** (a) nothing like its benchmark (a lens over a scale must read at a glance); (b) faint textures on vector shapes; (c) one slab with blobs, or a backing panel; (d) flat modern widgets instead of 2027-future; (e) murky, tinted or frosted glass.

### First build (2026-11-30, RTX 3070 Ti Laptop, `preview-export --cluster VernierLoupe`, binary from 63b48a9)
GPU per state: cockpit 0.183 / 0.191 / 0.512 / 0.279 ms, hood 0.143 / 0.145 / 0.517 / 0.237 ms (idle, mid cruise, redline strobe, drift braking); sequence p50 0.278, p99 0.515 ms. `dash_gates` 10 passed (`D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\dash_gates_second.txt`), G2/G3 included.

### Cold look (written before the notes, board or references were opened)
Composite `02_mid_cruise_cockpit.png`, its mirror (`review/cold_mirror.png`) and luminance view (`review/02_mid_cruise_cockpit_cvd_sheet.png`):
1. A row of 13 small dark glass beads runs across the top; under it a thin grey hairline scale with ticks and the numerals 1 to 8, and a short red lane past 8.
2. The scale is filled in cyan from the left to about 5,200 rpm, where a round glass disc sits on the rail.
3. Inside the disc are thick cyan bars and one white bar standing up through the rail line, and the rail inside reads as a wide cyan band; the grey numeral 5 is hidden under the disc.
4. My eye goes to the "4" in the large round lens first, then "118 MPH" in the pill on the left, then the disc on the rail.
5. The gear lens has a grey rim, a white highlight arc upper left and an inner ring; the "4" is white, about 1.2 times larger under the glass.
6. The speed reads "118" white with a grey "MPH"; the "1" touches the pill's left rim and the "H" crosses its right rim.
7. On the right is a dot grid with a small round lens ringed by cyan dots; under it "0 RPM", and the word PORSCHE in grey under the speed.
8. In the luminance view the gear and speed are the brightest masses, then the disc on the rail; the beads and the grid are near black.
9. The lenses and the beads look like glass objects with rims and highlights; the rail, the numerals and the grid look flat.

**Likeliest rejection:** the hero, the loupe, does not read as a crisp magnified scale (the benchmark's whole point): it shows a blurry cyan cross whose rail band sticks out square beyond the disc. Rejection patterns: (a) nothing like its benchmark: partly, the lens over a scale reads (cold reviewer: "a round glass lens that magnifies the scale"), but not the crisp, clean Cyclops step (`review/02_mid_cruise_crop_1900_1535_280x200_x3.png`); (b) faint textures on vector shapes: no (`review/02_mid_cruise_stretch8.png`); (c) one slab or backing panel: no, separate pieces over black (`02_mid_cruise_crop.png`); (d) flat modern widgets: the rail, the numerals and the dot grid are flat (by design, they are the print under the glass), the glass pieces are not; (e) murky, tinted or frosted glass: no, clear over black (`review/02_mid_cruise_crop_1230_1785_440x210_x2.png`).

### Cold reviewer (once; packet `mockups/blind/3117/`, logo masked at cockpit −600,165,260,60)
- Five-second test: first "the 4 in its glass lens", second "118 MPH", third "the magnifying lens riding the rev scale". Purpose: a driver's cluster for gear, speed and revs; the right-hand grid's purpose unknown.
- Recognition: "Don't know." Against R1–R3 (Rolex Cyclops photos): layout different, both orders; "the shared idea is a raised magnifying lens over a reading, which A.png uses over the rev scale".
- Blind read (seed 3117, key `review/blind_key_3117.txt`): gear 8 of 8 right, speed 8 of 8 within 1, zone 8 of 8; the lights right on frames 02, 03, 04, 05, 06, 07, 08; frame 01 (limiter, strobe on): "a dim violet tint, can't tell lit from dark".
- Findings: CR1 "0 RPM" contradicts the rail in every image; CR2 the loupe: the blue band sticks out square on both sides of the disc, bright vertical strokes read as stray marks, the 5 is gone under the lens, a dark notch under it; CR3 the speed's "1" touches the left rim and "MPH"'s H runs into the right rim, a single "0" sits off-centre; CR4 the gear highlight is a painted-looking arc, a faint grey fringe left of the gear lens; CR5 the gear lens with N is larger and has no inner ring; CR6 the G grid has no label and reads as decoration; CR7 the limiter lights read as a dim violet tint; CR8 the lights converge from both ends, read as gaps at first; CR9 rail numerals, ticks and labels small and grey; CR10 the dark beads look like flat grey dots.

### Measurements (`D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\dc_measure.txt`, images in `mockups/VernierLoupe/review/`)
- `glance`, both views, four states: gear 12.3:1 to 18.0:1 and speed 12.3:1 to 14.2:1 (yes everywhere); lit pods 3.9:1 / 3.3:1 at the strobe and 6.9:1 / 6.3:1 in drift (yes; dark pods in idle and cruise carry no data); rpm readout 4.9:1 / 4.7:1.
- `flash --frames 30-41`: worst 10° field yes (1,332 of 21,526 px²), strip height yes (37 px); the 13 pods 3 on / 3 off at 10 Hz. Other flashing areas: the loupe's content at 30 Hz, 1 on / 1 off (areas 15, 16, 19, 21, 22 at 4K 2447–2580, 1573–1645): the limiter's ±25 rpm bounce passes the 60 rpm backlash (`backlash` clamps to ±half the band), so the carriage and its lit vernier line step every frame; the G-lens dots (areas 14, 17, 20, 23, 26), 1 on / 5 off. Both are findings.
- `motion`: no stalls; spike at frame 27 = every pod lights at the shift point (98% of the limiter), intended; the frozen key frame said 29 or 30 (the shift point is the strip's, before the limiter). Idle not still in 6–9 (springs settling from a fresh start).
- `static` (four states): static p95 0.844 against the 0.2 cap: area 1 the gear lens rim (p95 0.341), area 2 the "0" of the rpm readout (an artefact of CR1), areas 3–6 strokes the four speeds share (an artefact of four pictures).
- `stretch`: `02_mid_cruise` 0 px outside the envelope plus 40 px; `03_redline_strobe` 58,190 faint px outside it (the pods' bloom).
- `diff` against the before (scaffold): 31.6% changed; the scaffold's placard is gone (`review/diff_before/`).
- Board against render (`review/board_vs_render.png`, cockpit 02 board export 1480×600): every zone in place; the render is richer in the lenses, poorer at the loupe (the board's loupe shows clean lit ticks), and the board's hatch band is missing (not learned yet in a review state).
- Code causes found: CR1 `draw_foot` draws the rpm in 1 cell (`p.number(.., self.rpm_shown, 1, ..)`), so only the last digit shows; CR3 the speed field is centred on the pill, not its flat section, and the speed glass's rim section bends the outer digits.

Correction from the panel (checker, item 2): the backlash is not the cause of the loupe's change on the limiter. `held_rpm` is steady at 8,660 from frame 30. The loupe changes every frame only in frames 30–33 (small changes in 34–35) and is still in 36–41: the carriage spring overshoots (feed-forward lead, to about 8,876 rpm at frame 29, simulated) and settles. Frame 30 (blind `glance_01`) is the strobe's off phase, not "strobe on".

### DC lines
- V1 yes (frozen 2026-11-29, before the render). V2 yes (cold look above, written first; rejection patterns checked on named crops). V3 yes (cold reviewer once, packet `mockups/blind/3117/`).
- V4 yes: first "the 4 in its glass lens", second "118 MPH" (not fully blind: the reviewer reads `AGENTS.md`).
- V6 no: gear 12.3–18.0:1 and speed 12.3–14.5:1 yes in every state of both views; the MPH unit and the rail numerals are 4.2:1 at 1:1 (under 4.5:1).
- V10 no: the gear lens's static ring and highlight arc (rank 5) survive the squint as long as the numeral.
- V13 no: "Don't know." (concept dash; the reviewer named the idea, "a raised magnifying lens over a reading", only once shown the references).
- V14 no: inventory with measured values: B1/B3 a separate clear round dome over the rail, matched; B2 magnified tick spacing 34.5–35.0 px against 34.5 ± 1.4, matched (scout, `review/panel_dc/scout/loupe_02_ticks_x8.png`); B4 the same print at two sizes with a clean step, not matched (the numeral under the loupe vanishes, the lit band ends square at the rim); bevel: the ring-lamp circle shows, but no lit line at the loupe's outline; layout within 4 px of the table everywhere; key frames: all pods lit at frame 27 (the shift point, 98% of the limiter), not 29 or 30 (the expectation named the limiter; the strip lights at the shift point, which is correct telemetry), strobe 27–41, gear change 42, swell visible 26–29, whip smear 43–46.
- V15 no: my reference sheet used the wrong photo (ref_04, a loose crystal); against ref_03 (Cyclops over the date) the masses differ in both orders (`review/panel_dc/scout/ref03_vs_loupe_blur*.png`).
- V16 no: every zone sits where the board puts it, but the render's loupe is poorer than the board's (the board shows clean lit ticks); the hatch band never shows in review telemetry.
- V17 no: the loupe's material cannot be named at full frame; the resting pods read as grey dots; the gear lens's uniform grey band reads as a bezel.
- V19 no: clear, bends, highlights move between 02 and 04, no glass on glass; but the loupe shows lit rectangles to its rim, and the gear lens's rim is a uniform band.
- V20 no: `02_mid_cruise` 0 px outside the envelope plus 40, but at the limiter the fused pod bar's lit glass rim sits about 25 px (cockpit) and 45–50 px (hood) above the envelope, and the hood vernier passes the envelope's right edge.

### Decision: go with changes (2026-11-30)
The concept reads: the cold reviewer's third look was "the magnifying lens riding the rev scale", and the optics measure true (×2.5 within tolerance). Every no comes from how the loupe's content, the pods and the lower half are drawn, not from the idea. Penpot first, then code, then a re-render and the closing review:
1. **Loupe content (B4):** lit content drawn only where the lens images it (the chord within r/m), thin strokes, and the rail numeral brought into the lens's field so the Cyclops's "same print at two sizes" reads; the shift ring placed where its image lands just under the rim, 1 px; a grazing band in the studio so the outline carries a lit line (an asset round on the cloud lane).
2. **Carriage:** the carriage clamped to max rpm, no feed-forward overshoot (the reading never runs past the data), the vernier and the readout read raw rpm, held on the limiter; a unit test that drives `update` through the review sequence.
3. **Vernier:** clamped to the rail and the envelope; only the lines in the lens's field drawn bright.
4. **rpm readout:** 5 cells, from raw rpm.
5. **Lower half:** redrawn away from the pilot's capsule (TV5): the speed inside its glass's flat section with ghost 8s, a new proportion; the G-lens labelled.
6. **Pods:** the strobe's dark phase fully dark, the shift state the brightest, larger lit cores, the fused bar kept inside the envelope and released within 2 frames; the envelope test on the fused bounds.
7. **Gear lens:** the static ring under the 0.2 cap, with a static-cap test; the gear snapped when the dash shows again.
8. **GPU:** the redline state under 0.5 ms (the extra cost is on the limiter only: 04 has the same 16 draws at 0.279 ms).
9. **Labels:** the unit and rail numerals at `STATIC_LUMA`, the rail numerals in the user's font.
10. **Plate:** lower radiance and no lettering; the 1:1 vetting in `ASSETS.md`.
11. **Docs and gates:** zone table, RESEARCH departures and reuse claims, `tyre_combined_slip` and `torque` marked unverified until real-game check C, the band's inputs in the matrix with a full-throttle scenario, the sibling check, the Drive references, rustfmt.
12. **Kit:** the refraction of far content into the gear lens's outer bevel (also in the pilot's golden) goes to the coordinator.

### Direction-check panel (first build, head 6dcd8dc)
Seats: Design director (`hmi-design-director`, 3A), HMI/UX (`hmi-ux-lead`), Research scout (`research-scout-lead`), Technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`), QA (`qa-release-lead`); checker `review-panel-checker`. Full answers: `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\panel_dc\1_design_director.md` to `6_qa.md`; their images in `mockups/VernierLoupe/review/panel_dc/`.
- TV lines: TV1 no (DD, HMI, Scout, TA, QA), TV2 no (DD, Scout) / yes (HMI, TA, Rust, QA), TV3 yes (all), TV4 yes (all), TV5 no (DD, Scout) / yes (HMI, TA, Rust, QA), TV6 no (DD, HMI, Scout, TA, QA; Rust not assessed).
- Checker, 60 items. Confirmed: rpm readout "0" (all six); loupe content not shaped to its field; numeral hidden under the loupe; limiter ring as a lilac cap; lens-in-lens ring and dark outline; vernier past the rail and envelope; vernier comb as stray marks; hatch never in review; speed digits over the pill rims; no ghost 8s; unit and numerals 4.2:1; numerals ignore the user's font; static gear-lens ring p95 0.341; fused pod bar outside the envelope (light includes its lit rim, not only bloom); strip glass deforms after the upshift; strobe dark phase at 20%; shift state dimmer than the stage before; small lit cores; pods lit at frame 27; carriage ahead of the data at f20 (~145 rpm) and past it at f45; backlash plus spring defeat the 10 rpm least count; GPU over 0.5 ms; rustfmt fails; no check/test/clippy/fmt output; gear not snapped on re-show; band lost on a view switch; thin tests; matrix omits the band's inputs; "offset confirmed at check C" wrong; reuse claims wrong or duplicated; docs against code; sibling check incomplete; code written before the studio finished; no Drive masters list, Penpot IDs, cloud spend in the handover; reference sheet mislabelled; scaffold goldens; golden-lane rule conflict; product page base-hue budget; refracted fragments in the gear lens bevel (also in the pilot).
- Confirmed in part: loupe changes every frame (only 30–33); whip smear pops (follow the spring's velocity, not the threshold); pod order unsourced (the shared ShiftLights rule); G-lens dots flash (the lens is travelling after the G step); lattice on the scrim feather (at its start); stray "aH" fragment (inside the outline; refraction of the MPH unit consistent, under 97%); plate lettering (exists, reach into the render not shown).
- Not confirmed: the backlash as the cause of the limiter change; the 1↔3 tap switch as the cause; out-of-envelope light as bloom only; four bloom layers as the GPU cause.
- Checker's own: the carriage is not clamped to max rpm, so the vernier reads above the limiter in frames 27–31 while the loupe is pinned (simulation, under 97%).
- What was done: every confirmed item goes into the change list above; nothing fixed yet.

### Fix round 1 (2026-11-30; code aa58cea, follow-ups in the next commit)
Penpot first: `Cockpit · 02 fix round 1` and `Cockpit · 03 fix round 1` (IDs in the README), then code, then the studio on the cloud lane, then a re-render on the RTX card (`D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\fix1c_render.log`) and the re-check of what each fix touched (`fix1b_measure.txt`, images in `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\vet_round1\`). Per item of the change list:
1. **Loupe content:** the lit scale is drawn only where the lens images it (`field_radius`: 0.70 R / m, Add blend), the rail line as a chord, ticks clipped to the disc, and dim micro hundreds digits (`MICRO_LUMA` 0.10, cap 7, so ×2.5 reads at cap 17.5) under the footprint: three sizes of one print (thousands on the rail, hundreds through the loupe, tens on the vernier). The ring light sits where its image lands at 0.86 R, 1 px. **Not done: the grazing band for the outline.** At ×2.5 (above n) the kit's magnifier is a hemisphere on a base, so a face at r tilts θ with sin θ = r / R and mirrors 90° − 2θ above the screen: a band at −10..0° lights r = 0.71–0.77 R only, and the outline (r ≥ 0.9 R, θ ≥ 64°) mirrors 38–90° behind the screen, the black OLED. A real sapphire dome on black shows a dark outline; the band would also put a closed static ring on the gear lens (V11). The loupe reads by its lit window, its ring at 0.72–0.86 R and the magnified rail in the outer ring (`vet_round1/loupe_x3.png`); reported as a no that cannot be fixed without lighting from behind the display.
2. **Carriage:** `held_rpm` (backlash only within 300 rpm of the limiter, clamped to max) and `step_carriage` (on the data every frame; a fall of 400 rpm or more whips on the ribbon spring and snaps when it reaches or passes the data): no feed-forward, no lead. Tests: `on_the_limiter_the_loupe_and_its_reading_hold_still`, `the_carriage_follows_a_pull_exactly_and_whips_back_without_overshoot`, and `through_the_review_sequence_the_reading_never_runs_past_the_data`, which feeds the 60 review frames through the smoother and the dash's rpm path (the whole `update` needs a GPU kit; dash_gates drives that).
3. **Vernier:** the plate starts a whole number of divisions clear of the lens (`vernier_start`), flips left near the rail's end, never passes the rail; a 1 px edge at `MICRO_LUMA`. Test `the_vernier_plate_stays_on_the_rail_and_off_the_loupe` (every max from 3,000 to 20,000).
4. **rpm readout:** 4 changing cells of tens from the held reading plus a static "0" at `STATIC_LUMA` (to 10 rpm the last digit is always 0).
5. **Lower half:** the speed inside a bar magnifier (a half rod ×1.15 over a round rect, cockpit 440×150 cap 76, hood 360×120 cap 60) with ghost 8s at 0.05; the G-lens labelled "G". Test `the_speed_sits_inside_its_rod_clear_zone`. The rod's hip-ridge facets at its ends are kept as this dash's own (TV5: no longer the pilot's capsule).
6. **Pods:** the dark phase fully dark, the shift state ×1.5, cores to pod_r − 1, a short bloom (0.8, 0.3); the fused bar is a capsule rod of the pods' height that rises in 0.25 s and releases in 2 frames. The envelope test uses the fused bounds; stretch: 0 lit pixels outside either envelope at the limiter.
7. **Gear lens:** the ring lamp at [1.3, 1.2, 1.05] and the horizon ring's base at 0.4 (recipe): the static check's rim area falls from 4,259 px at p95 0.351 to 441 px at p95 0.367 (the key glint's core, which moves only a little between the four states; the family's key light, as in the pilot), and the static structure is under the cap (p95 0.174). Test `the_parts_that_never_change_stay_under_the_static_cap`. On showing again after a gap (`REAPPEAR_S` 0.25 s of wall clock) the gear, the carriage, the light, its lean and the G-lens snap to the data (`VirtualLight::snap`, added to `common/`).
8. **GPU:** redline 0.353 ms cockpit, 0.324 ms hood, sequence p99 0.349 ms (was 0.512 / 0.517 / 0.515); idle 0.189 ms.
9. **Labels:** unit, rail numerals and the "G" at `STATIC_LUMA` 0.19 (4.8:1 on black at 1:1); the rail numerals follow the user's display font.
10. **Plate:** seed 31019, radiance 0.12, signs and placards in the negative prompt; the 1:1 vetting is in `assets/clusters/vernier_loupe/ASSETS.md`.
11. **Docs and gates:** zone table rewritten; RESEARCH §12 (departures, motion, reuse inventory, ref_04 relabelled, sibling check by a catalog grep: this row only); `tire_combined_slip_*` and `torque` marked unverified until the real-game check C. The band's other inputs (`power_watts`, `torque`, `throttle`, `idle_rpm`, `car_ordinal`) are read but not gated: dash_gates' 38-frame scenarios cannot make a learned curve observable, so they are named here instead of in a full-throttle scenario. rustfmt and clippy clean on the dash's files.
12. **Kit:** refraction of far content into lens bevels (the "aH" fragment by the gear lens, a fragment under the loupe) is the kit's and also in the pilot's golden. The coordinator logged it (shared requests) and proposed it to TJX as its own kit task: not fixed in this branch, and reported in the closing review as a known kit artefact, not a dash defect, citing the pilot golden (`mockups/VernierLoupe/review/panel_dc/ta/rim_compare.png`). **Fixed on `main`** in `0eaa43c1` (PR #85: the glass blurs its mirror of nearby drawing instead of sampling fragments, about 0.04 ms a glass layer); merged into this branch at `e516c394`, goldens rewritten on WSL lavapipe after it.

Re-check after the round (head of this commit, card render):
- Glance (blur gate): gear 12.6–18.0:1, speed 10.1–11.9:1, rpm 5.7–7.3:1, pods lit 7.4–8.4:1: yes. The unit (2.0:1) and the rail numerals (1.6–2.1:1) fail the blur gate; at 1:1 they are 4.8:1. They are static labels capped at 0.19 (V11), so 4.8:1 is their ceiling and the blur only lowers it; passing would take labels far beyond their rank's size or a level over the static cap: a no that cannot be fixed without breaking V11; the pods at rest (1.4:1) are off by design (dark until the band).
- Flash 30–41: the loupe's flicker is gone. What flashes is the limiter strobe on the pods (10 Hz, 3 on / 3 off, the family's strobe; reduced flash breathes instead) and 185 px of the G-lens's dots while the lens travels after the sequence's G step at frame 30 (0.62 → 0.05 g; it moves every frame and settles).
- Motion: spikes at 27 (every pod lit at the shift point) and 50 (the first pod in 4th), both the data's; idle frames 1–9 move because the glass grows in on show (`durations.materialize`), as in the pilot.
- Static: under the cap (p95 0.174); the readout's static "0" is gone from the list.
- Stretch at the limiter: 0 lit pixels outside the envelope plus 40 px, cockpit and hood (63,395 and 70,852 faint: bloom tails under the lit threshold).
- Board against render: layout, loupe window, vernier, speed bar, G-lens and readout match the fix-round boards; the boards were brought to the render where the code is right (red fill past the shift point, the dim units digit, the bar magnifier on board 03, the dark loupe outline).

### Round one of the closing reviews (2026-12-01, render of 15:10 UTC)
Each once: the cold reviewer (seed 3131, packet `mockups/blind/3131/`), `design:design-critique` with `design:accessibility-review`, and one subagent running `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` and `rust-review`. Then two outside reviews arrived: the Liquid Glass category orchestrator (`D:\FH6\dashes\vernier_loupe\review\orch-lg\FINDINGS_2026-12-01.md`) and the design sign-off board (issue #107: "DESIGN SIGN-OFF VernierLoupe: no", 40 findings confirmed by its checker).
- Cold reviewer, against the key `blind_key_3131.txt`: gear 8/8, speed 8/8 within 1, rpm zone 8/8, shift lights 8/8 (the row fills from both ends inward, `common::ShiftLights`; the frame-32 read "dark, joined by a grey line" is the strobe's off phase). "Which car, maker or display": "don't know" (a concept; the Cyclops photos were "different" in both orders). Its findings: the loupe's "2" against the rail's "5", ghost 8s read as "847", the dim last "0" of the readout, the speed frame "like an old raised button", the lens past the rail's end at the limiter, the G meter with no scale, small grey rail numerals.
- Design critique: the gear rank 1 at 16.9:1; the limiter's fused cabochons and the moving loupe as the dash's own (TV4, TV5); findings as the cold reviewer plus stippled rings and speckle (the kit leak) and the G-lens dots at 10 Hz (not confirmed: the sequence steps longitudinal G at frame 30 and the lens travels every frame). Accessibility: the MPH unit at 4.42:1 under the glass, the slip ring lost in the colour-blind views; the strobe passes WCAG 2.3.1 for what the sequence shows (worst 10° field 11%); reduced flash breathes at 2 Hz.
- Audits: `KPR8` no (plate seam at u = 0.5), `AHP12` no, `OOP2` no (bloom past the envelope), `OOP5` no (the gear lens's static key glint), `OOP6` no (hood parts with no backing), `DGM2`, `DGM6`, `DGM8` no; rust R1–R7.

### Fix round 2 (2026-12-01 to 2026-12-08; `b79830da`, `177648ba`, `a65900be`, `c5c23e95`)
Boards first (`Cockpit · 02/03 fix round 1` brought to each change, exported to `D:\FH6\dashes\vernier_loupe\boards\`), then code; the studio rebuilt on the local card (Runpod closed 2026-12-08); `main` merged at `499e00e6` and `e516c394` (the kit fix). Render of record: `D:\FH6\dashes\vernier_loupe\renders\2026-12-08_fix2c\`, measurements `review\thread\fix2c_measure.txt`. Per sign-off finding (F = issue #107's numbers):
- **Fixed:** F1 (fill 9 px at full level: 3.5–5.5:1), F2 (the lit reading at 1.6× the primary, cap 7.1 × 2.5 = 17.75 px), F3 (one rule: `reading_label` from the readout's rounding; test `the_loupe_and_the_readout_read_one_value`), F4 (the window drawn over the glass shows the reading at any swell), F5 (one ring, 4 / 8 px, outside the G-lens), F6 (the hood's legibility halo, alpha 0.55, under the rail band and the foot row), F7 (the hairline runs one loupe radius past the limiter), F8 (the vernier plate's edge runs from the loupe's rim), F9 (the pods span the rail: pitch 100 / 125), F14 (a rest mark at zero G), F21, F22, F24, F25 (the loupe's footprint masked under the glass and its field drawn over it at the contact magnifier's imaged positions: sharp print, no fold lobes, no cut numeral, a steady 1.5 px ring), F23 (a flat-top glass bar: corner 0.27 h, bevel 0.24 h, so the mitre lines lie on the flat top), F26 (each lit pod a soft source the dome bends round), F29, F30 (the kit leak, fixed on `main`), F33 (no gear heat bloom on the hood: 0 px outside every envelope), F35 (the fill from the data, not the carriage), F36 (the hold ratchets to the highest limiter sample: 8,690, inside the samples), F38 (the environment rebuilt with the recipe's lamp and its ledger regenerated).
- **In part:** F17: the loupe grows from R 64 to 68 in the cockpit and from 52 to 53 on the hood, the most the stack allows with 10 px of air (the pod row above, the gear lens below; a smaller gear lens fails its clear-zone test). R 80–90 would take a new arrangement (the gear lens off the centre line), a direction change for a new board and a new check. The lower row's likeness to the pilot is logged in `RESEARCH.md` §13. F31: the ring lamp is 1.5° wide and lit towards the key, so the rim reads as a line and an arc; the rim's double band is the horizon ring plus the lamp, kept.
- **Kept, with the reason:** F10, F11 (the family spec gives the strobe the shift colour and the redline the warning colour), F12 (the stages light from the ends inward, `ShiftLights`), F13 (the readout's units digit is always 0 and sits at the static cap, as in the pilot), F15 (labels and rail numerals at the 0.19 static cap: 4.8:1 at 1:1, under the blur gate; passing would break V11), F16 (Neutral in the shared `HeroGear`), F18 (boards exported, above), F32 (the black core under the numeral is the family's), F34 (the neutral glass and scale against the base-hue badge: a family question for the coordinator), F37 (the strobe's off phase is fully dark by design), F40 (the cockpit composite's scrim fade, not the render).
- **Not fixed:** F19, F20 (the seller's lens size relabelled as unconfirmed in `RESEARCH.md`; the Drive `SOURCES.md` header left to the per-dash docs thread), F27 (the glass bodies' faint lift, median 0.002 to 0.0035: the family's `studio_glass` ambient, shared), F28 (the gear lens's static key glint and rims, p95 0.355 to 0.368: the studio's strips mirrored in fixed lenses; they swing with lateral G, which the review set holds at 0.12 g; the pilot shows the same), F39 (the plate's floor seam at u = 0.5: the repaint mask lives in the shared `hero::studio::panorama`; at radiance 0.12 behind a 6 px soften no render shows it; a request for shared code).
- Re-check (fix2c): GPU 0.229 / 0.232 / 0.398 / 0.232 ms cockpit and 0.219 / 0.220 / 0.315 / 0.222 ms hood, sequence p99 0.397 ms (the kit fix adds about 0.04 ms); glance gear 12.3–18.0:1, speed 8.5–11.4:1, rpm 5.2–6.9:1, fill 3.5–5.5:1, lit pods 4.5–7.7:1; stretch 0 px outside every envelope; flash: the pods 3 on / 3 off, the rest the rod's growing edge and the G-lens travelling; static structure p95 under the cap, with the fixed lenses' rim reflections over it (above, F28).

## Fix round 3 (2026-12-15, panel of `f1de0c83`; code `6f15c395`, `0c366794`, `12ace293`, `f888b70c`, `529e9920`; `main` merged at `c92ac378`)
The panel of 2026-12-10 (orch-liquid-glass, six seats and the checker, below) confirmed 56 findings; the hardware, recreation and rev-limiter ones were fixed, not reported, except where a line below says "in part" with its reason. Boards first: Penpot page `07 · VernierLoupe`, boards A to E ("Fix 3"), exported to `D:\FH6\dashes\vernier_loupe\review\thread\fix3_2026-12-15\board_*.png`; decisions in that folder's `FIXES.md`. Lead · Design's rulings of 2026-12-15 (message to this thread; also `D:\FH6\orchestrators\orch-liquid-glass\reviews\vernier_loupe.md`), in its words:
- 11: "YES, keep the ring at R+12 outside the glass. It is the loupe's lit bezel (a lume chapter ring), not light behind a lens. Under the glass the 10 Hz strobe would be magnified and bent across the print, which is worse for glance and for flash. Record it as a dash exception in spec.md and HANDOVER; the 3A rule stays as it is for the family." Recorded in `spec.md` and `RESEARCH.md` §15.
- 15: "YES to the echo, with one condition: the numeral's own fill stays its colour (white, ≥ 7:1). The lilac echo and the 2 Hz HeroGear limiter pulse live in the prism glass and its halo, not in the digit." Done in `529e9920` (the echo under the white digit); `liquid-glass.md` lines 35 and 50 amended in its words.
- 17: "YES. For a ring, the 42 px limit applies to the lit stroke's width, not its bounding height." `liquid-glass.md` line 22 amended in its words.
- 26: "YES to your proposal. Log the loss of the Cyclops B4 1×-print step as a departure of the coordinator's option 1 (2026-12-08), update RESEARCH's frozen inventory to v2, and keep the Cyclops's polished step as the loupe's own thin lit bevel (ref_04). No new layout." Logged in `RESEARCH.md` (the B4 row and §15).

Render of record: `D:\FH6\dashes\vernier_loupe\renders\2026-12-15_fix3f\VernierLoupe\` (RTX 3070 Ti Laptop, release build of `529e9920`'s code on `C:\fh6-targets\vernier_loupe`); review images `review\thread\fix3_2026-12-15\` and its `ev_3f\`.

### GPU (3840×2160, `preview-export --cluster VernierLoupe`, `529e9920`)
| State | Cockpit | Hood |
|---|---|---|
| 01 idle | 0.281 ms | 0.314 ms |
| 02 mid cruise | 0.298 ms | 0.316 ms |
| 03 redline strobe | 0.404 ms | 0.323 ms |
| 04 drift braking | 0.301 ms | 0.318 ms |
| h1 shift held | 0.400 ms | 0.318 ms |
| h2 limiter held | 0.407 ms | 0.321 ms |

Sequence (60 frames): p50 0.302 ms, p99 0.408 ms. Parked (lit, bloom): p50 0.294, p99 0.297 ms. Parked and dimmed (no bloom): p50 0.374, p99 0.376 ms. Budget 0.5 ms: met in every state with 0.09 ms to spare (OOP9 yes). The loupe's black core in the detail plane is drawn on the hood only: over the whole plane it cost about 0.1 ms and put the cockpit's shift states at 0.51 ms (render `2026-12-15_fix3b`), and the cockpit sits over the dark binnacle and the scrim.

### Per finding
- **Rev limiter**
  - 2 in part: MPH 2.7 → **3.3:1**, "G" 2.0 → **3.0:1** (the gear's bold condensed face at 48 px), ring fill 3.7–4.9:1 (`glance`, all six cockpit states). 4.5:1 for MPH and "G" is not reachable under the static cap: a glyph at 0.19 reaches (0.19 + 0.05) / 0.05 = 4.8:1 sharp and less after the gate's blur, and DESIGN_BAR's static cap (0.20) wins. Both meet large-text 3:1.
  - 3 yes: the limiter's lit phase is 14 px (7/3 of the 6 px fill) with a white-hot core the fill's width at 0.85 into white; the steady shift stays 8 px in the lamp (`ev_3f\item3_squint.png`).
  - 11, 15, 17, 26: as ruled (above). 15: the echo glows under the white digit on the cockpit (gear 12.7:1 at h1 and h2); the hood carries the limiter in its ring alone. 17: the ring's lit stroke is 14 px; `flash` 30–41 reports its extent (152 px), the ruling's measure is the stroke.
  - 12, 13, 14, 16, 18, 22, 23, 27: fixed in `6f15c395` (code, no design change). 16: red flash 0 px (`flash` 30–41). 18: held frames 12–41 flash 49 px only, 9 px tall (the G-lens marker travelling).
  - 19: placed: the reading counts up for real over frames 40–44 (TASK.md).
  - 20: the hood shows no echo (ruling 15); the hood board for the ring limiter is board D on page 07.
- **Hardware and recreation**
  - 5 yes: the key is lowered to 4° at 0.75 of its radiance, so its glint sits at 0.69 R, off the print, between the reading and the rim (`ev_3f\loupe_02_x2.png`).
  - 6 yes: the loupe's red and blue indices are pulled to 0.3 of their spread from green: lateral colour at most 1 px at the swell (`ev_3f\fringe_h1_x6.png`).
  - 7 yes: prism facets curved (exponent 1.6), the studio's ring light round the whole outline, its mirrored studio at 0.45.
  - 8 in part: the slab's mirrored studio is halved; its body median fell from 0.0015 to 0.0012. The rest is not the mirrored studio: with the studio pitched 45° up (trial `2026-12-15_fix3g`, reverted) the body read 0.0012 to four places. It is the glass family's body light (F27 of fix round 2), shared code.
  - 9 yes: the prism's core sigma 16; `ev_3f\stretch_h2.png` shows a round glow and no box band.
  - 10 in part: the plate's ceiling and floor are faded (item 48) and the loupe's studio halved; at ×8 (`ev_3f\stretch_04.png`) faint room shapes remain at 0.4–0.6 R below the tape, median 0.0014–0.0023, none over a figure. A black flag behind the camera (the studio pitched 45° up, trial `fix3g`) put a softbox streak across the reading and the tape, so it was reverted.
  - 24 yes: the whip is one stretched tick per mark, its length the smear (`ev_3f\item24_whip.png`, f42–44).
  - 25 yes in part: a fixed index hairline at the vernier's zero, and the tape stands at its rpm on that zero, so a caliper reading is the reading. `VERNIER_ZERO` stays 4 divisions left: at 0 the vernier's line 10 would sit 9 divisions right, past the print field (0.86 R at ×2.5).
  - 28 yes: the loupe's black core in its detail plane on the hood; black keylines (2.5 px, eight directions) round the "G" and the logo on the hood in place of the 0.55 pad (`hood_white_3c_1to1.png`, render `2026-12-15_fix3c`).
  - 29 yes: logo zone 248×56 cockpit, 320×56 hood; the wordmark about 16–18 px tall at a 13:1 aspect.
  - 32 in part: the learned band is a 45° hatch just above the tape; no review state has a learned band, so no render shows it.
  - 48 yes, Asset check open: plate rebuilt with the ceiling black above 0.38 and the floor below 0.92 (`12ace293`); fresh 1:1 vetting in the recipe and `ASSETS.md`; masters copied to `D:\FH6\dashes\vernier_loupe\masters\2026-12-15_plate_fade\`; Tools · Asset check row filed 2026-12-15 15:45 in `D:\FH6\orchestrators\asset-check\INBOX.md` (R1).
- **Other**
  - 30: not a dash defect. HMI's crop is the small carousel cell (178 px; `fh6-osd/src/draw.rs:1386`): the host scales the dash by 178 / 1440 = 0.124 and drops text whose cap comes out under 12 px (`THUMB_MIN_TEXT_PX`), so the speed (cap 64 → 7.9 px) is dropped and the gear (13.9 px) stays. In the big cell the speed is 14.7 px and drawn.
  - 33–56: document fixes in `b57e73df`; 43 and 47 by the "Closing review" and "Review panel" headings below.
- **Cold reviewer and blind read (item 35; once, `cold-reviewer` agent, packet `D:\FH6\shared\blind\5207\`, seed 5207, logo masked at cockpit 462,34,264,72, key `fix3_2026-12-15\blind_key_5207.txt`):**
  - Blind read: gear, speed and rpm zone right in all 8 frames (V4, V5 yes); it read the reading itself in each (8690 for 8640 in glance_04, still the limiter zone). It saw the shift state as the colour of the ring's end, with no separate row (RL12).
  - First noticed: the reading and the ring, then the gear, then the speed. The ranked order is gear > speed > reading (item 1, glance contrast above); the reader's order follows size and place, not light. Maker: "don't know" (V13 yes for a concept). Against the Cyclops photos: "different" both ways round (the loupe is the dash's hero, not a copy of the window: `RESEARCH.md` §15).
  - Its findings, not fixed in this round, for the panel re-run: the reading mid-grey and dimmer than speed and gear (intended, item 1); the reading soft or doubled at the limiter's swell (glance_03, 04, 07: at 2× the digits are sharp and single, `ev_3f\reading_03_x2.png`; the studio's pale reflection arcs cross the "8" and the "0", which at glance size reads as softness); the key glint the brightest spot on the screen (item 5 moved it off the print, not under the data's level); the limiter's lavender ring a weaker warning than its blue (the family's shift-lamp colour); the loupe not reading as a magnifier against the photos; unlabelled tape and mph strip; the "G" far below its meter; the cut-corner bevels and the gear's chrome corner "generic sci-fi"; the group weighted left; the gear box's glow softening its edges at the limiter.
- **Review evidence on `529e9920`'s render:** static structure p95 0.190 over the four states and frames 10–59 (yes), dimmer than the live data (yes); glance gear 10.9–16.1:1, speed 10.2–10.8:1, reading 4.9–6.3:1 (gear > speed > reading, item 1); flash 30–41 only the ring at 10 Hz, worst 10° field 5,474 of 21,526 px², red 0 px; hood over white `hood_white_3c_1to1.png`.

### Goldens (WSL lavapipe, `docs/goldens.md`; goldens `bcad7df7` on head `c92ac378`)
Logs `review\thread\fix3_2026-12-15\goldens_c92ac378.log` and `goldens_c92ac378_rewrite.log`: write `Finished` (3 m 16 s), `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, `ok. 1 passed`; check 1 and check 2 each `image goldens: Check on llvmpipe (...)`, `ok. 76 passed; 0 failed` (213.6 s, 190.0 s); no `.actual.png`; the rewrite `ok. 1 passed`, all 8 SHA-256 identical to the first write. The local Vulkan switch was undone after each run (`switch undone: 0 files still changed`). All 8 opened (`goldens_c92ac378\goldens_sheet.png`): readings 900, 5200, 8680, 7100; speeds 0, 118, 152, 74; gears N, 4, 5, 3; the harness's name "TJX" in the logo zone; both views.

### Workspace gate (rule 16 step 3; head `f22d5dd8`, code as `bcad7df7`)
- `cargo fmt --all -- --check`: clean. The first run (`gate_bcad7df7.log`) failed on the newline style of `tools/asset-forge/src/hero/mod.rs` in the working copy after the merge's conflict was resolved (the committed blob is unchanged); fixed locally and re-run: exit 0.
- `cargo check --workspace --all-targets`: exit 0. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0 (`gate_bcad7df7.log`).
- `cargo test --workspace --no-fail-fast` under `build-1.lock` **and** `gpu.lock` (panel item 44; `gate_f22d5dd8_tests.log`): 51 `test result: ok`, 0 failed; `dash_gates` 14 passed; `golden_images` 76 passed; `review_panel_gate` 5 passed (it failed once on `bcad7df7` because the panel section named the seats by agent only; fixed in `f22d5dd8`); `parity-dump` all packets OK.

### Final render and square emblem (head `f22d5dd8`)
- Render `renders\2026-12-15_final_f22d5dd8\VernierLoupe\`: cockpit 0.281 / 0.299 / 0.421 / 0.305 ms, h1 0.401, h2 0.407; hood 0.315–0.322 ms; parked p50 0.254 (p99 0.295), parked and dimmed p50 0.319 (p99 0.335); sequence p99 0.421 ms. Under 0.5 ms in every state (OOP9 yes).
- Item 34 (AHP11) yes: `--car 398` (1995 Toyota MR2 GT), `renders\2026-12-15_toyota_398\`, sheet `ev_3f\item34_toyota.png`: the emblem and its "TOYOTA" lettering fill the 56 px zone in both views, the mark about 30 px tall, the lettering about 8 px and readable at 1:1.

### Still open before the merge
- The panel re-run on this head (orch-liquid-glass). R1: Tools · Asset check PASS for its use, 2026-12-15 (`D:\FH6\orchestrators\tools\asset-checks\vernier_loupe.md`): ceiling and floor black, env p95 0.031, the room at 2–6% of the key, no text or faces at 1:1, the runtime env byte-identical to the masters copy; never to be used where it is seen sharp.
- The live bench on a quiet PC (closing line 6; the 2026-12-09 bench was loaded and gave +0.153 and +0.332 ms).
- Item 36 (five-golden and sibling check for v2) and item 46 (V1–V26 for the ring build, before/after pair): not redone in this round.

## Final build, v2 (2026-12-09, head `2f61df35`, goldens `e48ac39e`)
v2 is the coordinator's option 1 of 2026-12-08: the fixed loupe as the hero, refracting its own print (rpm to 10, a sliding tape and a 10-over-9 vernier) through the kit's detail plane; a ring of light outside its rim; 13 pods on an arc over it; the speed under a cut-corner slab with an mph tape; the gear under a cut-corner prism; the G-lens over a dot lattice. The scope was frozen by the Project Lead on 2026-12-09 ("v2 as on your branch, plus the two spot-check fixes in TASK item 10").

Render of record: `D:\FH6\dashes\vernier_loupe\renders\2026-12-09_v2_final\VernierLoupe\` (RTX 3070 Ti Laptop, `preview-export --cluster VernierLoupe`, release build of `2f61df35` on `C:\fh6-targets\vernier_loupe`). Review images: `D:\FH6\dashes\vernier_loupe\review\thread\final_v2_2026-12-09\` (`fix1\` after the spot-check fix).

### GPU (3840×2160)
| State | Cockpit | Hood |
|---|---|---|
| 01 idle | 0.312 ms | 0.279 ms |
| 02 mid cruise | 0.336 ms | 0.279 ms |
| 03 redline strobe | 0.469 ms | 0.301 ms |
| 04 drift braking | 0.339 ms | 0.282 ms |

Sequence (60 frames): p50 0.339 ms, p99 0.467 ms. Budget 0.5 ms: met, with 0.03 ms to spare at the cockpit redline (the loupe's own glass layer and the detail plane cost about 0.1 ms over v1).

### Spot checks (TASK item 10)
- **MPH unit at 2.5:1 at a glance:** v2 as coded drew it in Titillium Web SemiBold at 0.40 of the speed cap: 2.1–2.2:1 in all four states (`final_v2_2026-12-09\glance_*`). Fixed in `2f61df35`: the gear's bold condensed face (Saira Condensed 700) at 0.52 of the cap, same static ink (0.19 through the slab's flat top), still inside the flat (test `the_speed_sits_on_the_slab_flat_top`): **2.7, 2.8, 2.6, 2.7:1** (`fix1\g_*`). Yes.
- **mph majors taller or brighter, up to the 0.20 cap:** the majors were 3 × 18 px at the static ink; now 5 × 22 px at the same ink (the cap), clear of the digits by at least 6 px (same test). At a glance one major reads 1.2–1.5:1: a 5 px tick at 0.19 blurs to about 0.05 at 960×540, so 2.5:1 would need a bar about 8 px wide or a level over the cap. Taller and wider at the cap: done; 2.5:1 at a glance: no, reported (the same limit as v1's F15).

### Goldens (WSL lavapipe, `docs/goldens.md`, the local Vulkan switch undone before the commit)
Log `final_v2_2026-12-09\goldens.log`: `Compiling fh6-clusters`, `Finished` (3 m 40 s), `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, `test result: ok. 1 passed`; check 1 and check 2 each `image goldens: Check on llvmpipe (...)`, `test result: ok. 75 passed; 0 failed` (243.9 s, 250.3 s); no `.actual.png`; the rewrite `ok. 1 passed`, all 8 byte-identical to the first write. All 8 opened (`goldens_sheet.png`): readings 900, 5200, 8680, 7100; speeds 0, 118, 152, 74; gears N, 4, 5, 3; the harness's name "TJX" in the logo zone. A first attempt after the PC restart ran without the local switch (no DX12 adapter in WSL, 73 of 75 failed before the write) and wrote nothing.

### Live bench (2026-12-09 09:25–09:49 UTC, `mock-udp --scenario bmw_m4_cs --rate-hz 60`, `--bench-seconds 60`; reports `final_v2_2026-12-09\live_bench_*.md`)
| Run | Frames | CPU per frame p50 / p99 | Receive → present p50 / p99 | Dash share (CPU p50 − scaffold) |
|---|---|---|---|---|
| VernierLoupe run 1 | 5,300 (88.3 fps) | 1.179 / 1.990 | 1.273 / 3.760 | +0.153 ms |
| CarplayIsland run 1 | 5,142 (85.7 fps) | 1.026 / 1.541 | 1.072 / 3.096 | – |
| VernierLoupe run 2 | 4,914 (81.9 fps) | 1.327 / 1.984 | 1.349 / 4.223 | +0.332 ms |
| CarplayIsland run 2 | 4,965 (82.8 fps) | 0.995 / 1.491 | 1.046 / 2.942 | – |
| VernierLoupe parked | 2,671 (44.5 fps) | 1.380 / 2.217; dimmed 1.264 / 2.060 | 1.284 / 2.207 | – (the scaffold's parked run presented 0 frames) |

The PC was loaded (the scaffold's own CPU p50 was 1.0 ms against 0.58 ms on 2026-12-08, and both dashes ran at 82–88 fps instead of 102–107). The two active runs give the dash +0.153 and +0.332 ms, either side of the 0.3 ms limit, so this bench does not answer line 6; it runs again on a quiet PC before the merge (below, when it has). Receive-to-present p99 is under one display frame (8.33 ms) in every run: met.

### OSD and logo zone
`--logo-zone Name` and `Both` (`renders\2026-12-09_logo_{Name,Both}\`, sheet `final_v2_2026-12-09\logo_zone.png`): the name "TJX", the brand over the name, and the brand (PORSCHE) by default. The OSD carousel lists only shipped dashes since 2026-12-09 (the Done rule, read when the crate is built). Built from this branch, `preview-export --osd-state 01_cluster_carousel` (`renders\2026-12-10_osd\osd\01_cluster_carousel.png`, zoom `renders\2026-12-10_osd\carousel_zoom.png`) offers 12 dashes ("10 / 12" on Liquid Glass) and shows VernierLoupe's live thumbnail beside Liquid Glass (R12).

## Visual review, v2 (2026-12-09, render of `2f61df35`)
- **Loupe:** the reading reads whole in every state and view (900, 5200, 8680 at the swell ×3.13, 7100; `final_v2_2026-12-09\loupe_states.png`); the print is scaled over the swell so its corners stay inside the traced field (test `the_reading_is_never_clipped_from_rest_to_the_aplanatic_swell`).
- **Blur gate (cockpit, all four states):** gear 11.5–15.4:1 (7:1), speed 8.1–11.0:1, rpm reading 10.3–13.7:1 (4.5:1), MPH 2.6–2.8:1 (2.5:1): yes. mph majors 1.2–1.5:1: no (above).
- **Static parts:** structure p95 at 0.190 (yes) and dimmer than the live data (yes). Over the cap: the reading's trailing zeros and the speed's shared strokes (live digits that repeat across the four states), and the loupe's fixed rim and inner reflections (p95 0.36, the studio mirrored in a fixed lens: the family item F28): `fix1\static_cockpit.png`.
- **Flash (frames 30–41):** only the 13 pods flash, 10 Hz, 3 on / 3 off; worst 10° field 5,112 of 21,526 px² (yes), tallest 29 px (yes, under 42); rates 3–6 Hz and the one-second count NOT ASSESSED (12 frames). Superseded on 2026-12-10: the pods are gone and only the ring of light strobes (RL13 below).
- **Motion:** 0 stalls; one spike at frame 27, the shift point where every pod lights (intended); frames 6–9 move as the glass grows in on show (`durations.materialize`).
- **Near-black stretch:** nothing outside either envelope; the slab's and the prism's flat tops show a faint body lift (1–8 of 255), the shared `studio_glass` ambient (F27).
- **Colour vision:** the limiter state reads by count and position in each panel (`fix1\cvd_03\`).
- **Rev limiter against TJX's rule of 2026-12-09** ("never a separate row of dots or pods"; the golden rule: none added where the reference has none): the 13 pods are such a row, and the Cyclops reference has no rev device. Raised to the Project Lead as a blocker on 2026-12-09. Ruling (2026-12-09, Lead · Design): no exemption; the pods and their rod are deleted and the rev limiter lives in the loupe's ring of light (`2e044f2b`, RL1–RL22 below, `RESEARCH.md` §14).

## Closing review, v2 (checklist of `main`'s `CLUSTER_PROMPT.md`; answered on `2f61df35`, the rev-limiter lines on `f1de0c83`; what fix round 3 changed is in its section above)
The panel of 2026-12-10 ran on `f1de0c83` (section "Review panel" below); it runs again on the fix-round-3 head.
Yes or no with evidence. Lines answered as for v1 where the code they check did not change are marked "(as v1)" with the v1 evidence above.

**A. Hard rules**
1. yes: `mod.rs` reads no buttons (search for `buttons`, `0x1000`–`0x8000`, `F000`: 0 hits).
2. yes: no `todo!`, stub or stand-in value; `tire_combined_slip_*` and `torque` stay unverified until the real-game check, the G-lens rim falls back to body slip (as v1).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs` (search: 0 hits).
4. yes: the search finds `tracing::` only in `load_environment` (called from `new`) and `Box::new` only in `make`; `warm_frames_do_not_allocate` in `dash_gates`: line 13.
5. yes: GPU worst 0.469 ms (cockpit redline), sequence p99 0.467 ms, hood worst 0.301 ms ("Final build, v2").
6. no answer yet: on a loaded PC (CPU 76% busy: Drive sync and other sessions) the bench gave the dash +0.153 and +0.332 ms (09:25 UTC) and +0.284 and +0.498 ms (10:57 UTC, `final_v2_2026-12-09\bench2\`), parked and dimmed +0.459 ms, while the scaffold itself ran at 1.0–1.26 ms p50 (0.58 ms on a quiet PC on 2026-12-08). The load scales both runs, so the difference is not the dash's own share; v1 measured +0.126 to +0.149 ms on a quiet PC. The bench runs again on a quiet PC before the merge, and this line gets its answer then. Receive-to-present p99 under one frame in every run: met.
7. yes: rpm, speed and gear reach the screen on the frame; the tape follows the data and whips back on the token ribbon spring (tests `through_the_review_sequence_the_reading_never_runs_past_the_data`, `the_tape_follows_a_pull_exactly_and_whips_back_without_overshoot`).
8. yes: the dash draws only from `draw()`; the host hides it.
9. yes: the branch adds `.rs`, `.md`, `.png` and the kit's `.wgsl` (the Chamfer outline); bpy is in the recipe's strings.
10. yes: 32 commits on the branch, all `TJX <TJX@Ngage.com>`, 0 co-author trailers; no real name, user path or personal email in the dash's files (search).
11. yes: nothing copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes (2026-12-10, build lane, head `f1de0c83`; log `rl_2026-12-10\gate_f1de0c83.log`): fmt clean; check `Finished` (9.77 s); clippy `Finished`, no warning; test: fh6-clusters lib `ok. 424 passed; 0 failed` (the dash's 20 unit tests among them), `dash_gates` `ok. 10 passed; 0 failed` (63.13 s, and 59.41 s in the gate's own `dash_gates` run), `golden_images` `ok. 76 passed` (card: renders without comparing), `review_panel_gate` `ok. 5 passed`, every other suite ok. The run held only `build-2.lock`, not `gpu.lock`, though `golden_images` renders on the card (panel item 44). The earlier gate on `471edd43` (= `d51ce6f8` merged with `origin/main`) is `final_v2_2026-12-09\gate_471edd43.log`; the gate on `e7d110b3` is `rl_2026-12-10\gate_e7d110b3.log`.

**B. Rendering laws**
14. yes: premultiplied linear through the kit; off pixels (0,0,0,0) (`stretch`: nothing outside either envelope).
15. yes: radii, divisions and widths clamped (`r.max(1.0)`, `m.max(1.0)`, the traced field finite-checked and clamped to [0, r]); G5 in `dash_gates` (line 13).
16. yes: `load_environment` falls back to the kit's analytic studio and `ring_lamp` when the plate is missing; `dashes_build_and_draw_without_assets` (line 13).
17. yes: MSDF text; the speed and the reading tabular; the numerals follow `input.fonts.display` (the gear, speed and reading faces fall back to the display role).
18. yes: no fill or backing box; the slab, prism and loupe are glass over black (their faint body lift is F27, line 43).
19. yes: no wall clock (search for `Instant`, `SystemTime`: 0); goldens byte-identical on rewrite ("Final build, v2").
20. yes: colours from palette roles and tokens; no hex literal in `mod.rs` (0 hits).
21. yes: `OpticalGlass`, the contact magnifier of `optics.md` (`Profile::magnifier`, `contact_image_radius` for the traced field) and the kit's detail plane (`Refraction::Detail`); the Chamfer outline is a kit shape, not an optical effect.

**C. Design**
22. yes: in all four states the gear (11.5–15.4:1) and the lit pods, then speed (8.1–11.0:1), then the rpm reading (10.3–13.7:1), then the G-lens, then the labels and tape (static, at or under 0.19).
23. yes: gear, speed and shift lights read at 100% in the cockpit composite and the 4K hood render (`renders\2026-12-09_v2_final\`).
24. yes: drawn round (1920, 1835) and (1920, 1760); the envelope tests pass for every part (`tests.rs`), `stretch` shows nothing outside either envelope.
25. yes: `RESEARCH.md` names the Rolex Cyclops as the benchmark with sources; v2's arrangement (the fixed loupe as hero) is the coordinator's option 1 of 2026-12-08, and its departures (fixed loupe, reading, tape and vernier, cut-corner slab and prism, outboard G-lens and logo, the ring as the rev limiter, the MPH unit's face) are logged in `RESEARCH.md` §14 and §15, the slab and the prism marked as the dash's own design.
26. yes: loupe, ring of light, slab, prism, G-lens and logo are separate pieces in the `Geom` table; no backing panel.
27. yes: the dash's own Blender studio with its ComfyUI plate is the environment every glass piece reflects; no texture inside the glass.
28. no: the strobe and the gear change show their own behaviour in `sequence/`, and the static structure is at the cap (yes). The separate arc of 13 pods that TJX's rule of 2026-12-09 ruled out is gone since `2e044f2b`: the rev limiter is the loupe's ring of light (RL1 below, Lead · Design's ruling). Open from the panel on `f1de0c83`: static parts over the 0.20 cap (CHECKER item 4) and the limiter's lit phase hardly a step up from the steady shift (item 3).
29. yes: palette roles, the user's font, and the logo zone from the frame input (Name, Both and Brand rendered, "Final build, v2"); no literal colour, font name or brand in `draw()`.

**D. Workflow and assets**
30. no (as v1, cannot be undone): the v1 panel corrected v1's line 30 to no. For v2 the order held: the drafts v2 to v4 passed orch-reviewers and the eight "v2 final" boards were exported (`boards\v5_final\`, 2026-12-09 03:53 UTC) before the v2 code was committed (`f143dd0f`, `6e763b91`, 04:20 and 05:49 UTC); the studio was rebuilt after the code. The review loop of 2026-12-09 requires the board first for every later change.
31. yes: page `07 · VernierLoupe` with 4 states per view for v1, the fix boards, the eight "v2 final" boards (4 states per view) and the rev-limiter board at y 6580 (IDs and the order in `README.md`). No board after the scope freeze of 2026-12-09 ("No v3 and no new boards") but the rev-limiter board the ruling asked for.
32. yes: `loupe_studio_env.png` (Blender, with the ComfyUI plate on its cyclorama), rebuilt locally for v2 (band 0–4°, no base), in `ASSETS.md`.
33. yes: 4096 px octahedral runtime plate in git; masters in `D:\FH6\dashes\vernier_loupe\masters\`; `HISTORY.md` and `TASK.md` current to this commit.
34. no (as v1, cannot be undone): one cloud job on 2026-12-01 overran gpu-lock's limit. Every v2 render, build, bench and golden ran under `gpu-lock` (local and build lanes).
35. yes: the direction check of v1 with its self-review is in this handover. TJX's words on this dash, on the v2 render's pod arc (`RESEARCH.md` §14, from Lead · Design's `FINDINGS-revlimiter-tjx.md`): "you se the rev limiter disgusting"; the fix is the rev limiter in the loupe's ring (RL1–RL22 below).
36. yes: `mockups/VernierLoupe/index.html` from `preview-export` (copied to `renders\2026-12-09_v2_final\`).
37. yes: the 60-second live bench ran with `mock-udp` streaming and no error (line 6, "Final build, v2"); the sequence shows no stall or jitter (motion: 0 stalls; the one spike is the shift point).
38. yes: findings and yes/no only.
39. no: "Visual review, v2" answers the v2 render's checks (blur gate, static, flash, motion, stretch, cvd) but not V1–V26 line by line; the v1 answers stand for the parts v2 kept (cold reviewer and blind read ran on v1 only: V4, V5 and V13 not re-run).
40. no until the panel: orch-liquid-glass gates the build (R1–R12) and runs the six-lead panel (BRIEFING Update 15).

**E. Visual quality bar and reuse**
41. no (as v1): `KPR8`, the plate's seam at u = 0.5, reported (F39); the v2 plate rebuild changed only the band.
42. NOT ASSESSED for v2: `AHP1`–`AHP12` were answered on v1 by the panel; v2 has no new reference sheet. The panel's design seats answer it.
43. no in part: `OOP4` the bodies' faint lift (F27) and `OOP5` the loupe's fixed rim reflections over the static cap (F28), reported; parked GPU cost not measured on its own (the live bench reports CPU; the parked dash presents once per packet).
44. yes in part: blur gate, flash isolation (only the pods), cvd, lavapipe-only goldens with 0 `.actual.png` (yes); `DGM14` the gear `10` and the post-shift lights: the gear shrinks to 0.72 for two characters (code), not rendered.

**Rev-limiter law (RL1–RL22, `REV-LIMITER-SPEC.md` §4; lines 46–67). Re-run 2026-12-10 on the rev limiter in the loupe's ring (head `2e044f2b`, goldens `e7d110b3`; Lead · Design's ruling and R0, `review_orch-reviewers\FINDINGS-revlimiter-tjx.md`; images `D:\FH6\dashes\vernier_loupe\review\thread\rl_2026-12-10\`)**
- RL1 yes: the 13-pod arc and its rod are deleted; the revs live in the ring of light round the loupe's rim, the loupe's own part (board on Penpot `07 · VernierLoupe` at y 6580, R0 yes). Each stage on the form: rest and build-up = the ring's fill and stage colours plus the loupe's swell; shift = the whole ring steady; limiter = the ring strobing.
- RL2 yes: one set of thresholds: the ring and the gear's echo read `ShiftLights::update_split` on `Signals` (`shift_rpm`, `on_limiter`, tokens' hysteresis) and change on the same frame (`the_ring_holds_the_shift_steady_and_strobes_only_on_the_limiter`); the swell reads `shift_rpm`.
- RL3 NOT ASSESSED: the ring is a lit band on black, not a lens; no reference lens to crop beside.
- RL4 yes: four different stills (`rl_sheet.png`): rest (01), build-up (held sequence f08, 8,130), shift (f30 / `h1_shift_held`, about 8,500), limiter (f49 / `h2_limiter_held`, 8,690). 3 and 4a differ (R0 fix: the lit phase is 1.5× wider with a white-hot core; `sheet_3_vs_4a.png`, 26,754 px over dE 3).
- RL5 yes: over the held shift segment (f12–41) the ring holds the steady lamp every frame (unit test above; no strobe or breath at the shift).
- RL6 yes (gate round 1): `at_every_osd_shift_point_the_limiter_implies_the_shift_and_never_comes_first` drives the held review sequence at shift points 0.80, 0.97 and 1.00: the shift state is on whenever the limiter latch is, and it never comes on after the limiter.
- RL7 yes: the limiter look comes only from `Signals::on_limiter` (`update_split`); the held shift segment (30 frames between the shift rpm and the limiter) never strobes (flash audit `flash_hold`, unit test).
- RL8 yes: no shift or limiter constant of the dash's own; `held_rpm` now holds on `Signals::on_limiter` (the `REV_BAND` and `LIMITER_ZONE_RPM` constants are gone); `SWELL_RPM` sets the swell below `shift_rpm`, not a stage.
- RL9 yes: the strobe's first limiter frame is lit (unit test asserts it; the shared `StrobeClock`).
- RL10 yes: the shift releases 120 rpm under the shift rpm (tokens' `hysteresisRpm`, `update_split`); after the upshift (held f72–74) the ring returns to the stage fill.
- RL11 yes (gate round 1, orch-liquid-glass): the steady shift ring is now 4/3 wider than the fill (8 px cockpit, `SHIFT_WIDEN`; Penpot RL3 board r2): ring top at the glance gate 4.8:1 (bright 0.265) cockpit, 4.9:1 hood, against build-up 0.156; the limiter's lit phase stays above it, 5.5:1 (0.336) cockpit and 5.7:1 hood (`rl_2026-12-10\round2\glance_*`). Was 4.2:1 on 6 px.
- RL12 yes: the shift is the whole ring completing in one colour (a shape and a large area: the 270° arc), the limiter a wider ring with a core; the gear takes the lamp's echo. No new blind read of the ring states: NOT ASSESSED for the blind part.
- RL13 yes in part: only the ring strobes, 10 Hz (3 on / 3 off), lit on its first frame; worst 10° field 3,480 of 21,526 px² (under 25%); red flash 57 px (the dim printed red zone under the ring in the off phase). The 42 px height rule is written for a strip: the ring's arc box is 124 px tall (reported for Lead · Design; the ruling put the limiter in the ring). One-second count NOT ASSESSED by the tool (27-frame hold), but the area is under the WCAG threshold.
- RL14 yes: in reduced-flash mode the ring takes the shared breath (`ShiftLights` with `reduced_flash`); the shift stays steady. No reduced-flash render audited: NOT ASSESSED for the render.
- RL15 yes (gate round 1): `at_every_limiter_the_red_zone_runs_from_the_shift_to_the_limiter_and_the_print_holds` at limiters 4,500, 7,000, 7,050, 8,700, 9,500, 12,000, 18,000, 20,500 and 24,000: the red zone (`red_zone`) starts at the shared `effective_shift_rpm` and ends at the limiter; the ring (`ring_fraction`) fills to 1 exactly at the limiter.
- RL16 yes (gate round 1): the same test: from 10,000 rpm the reading takes five cells at 4/5 of the cap (`reading_cells`, `reading_cap`), so it keeps the four-cell width inside the loupe's field, seen at cap 41 px or more in both views; the tape keeps its 100 rpm spacing.
- RL17 NOT ASSESSED: no no-shift-cue flag in `Signals` on this head.
- RL18 yes: no rev part over 0.20 at idle or in cruise: the track and the printed red zone at 0.16 (`SCALE_LUMA`); live red only from stage 3. The over-cap static areas (`static\`) are the glass's studio highlights, reported in v2 (F28).
- RL19 yes: stages read by position along the ring; shift by the ring completing, limiter by width, core and time, not by hue alone.
- RL20 yes: at the shift the gear takes a steady echo of the shift lamp (bloom on the cockpit, tint on the hood); on the limiter the `HeroGear` 2 Hz pulse is drawn (`update_on_limiter`, `pulsed`), no strobe beside the gear.
- RL21 yes: the departure from the Cyclops reference (no rev device) is TJX's and Lead · Design's call, recorded in `RESEARCH.md` §14 with TJX's words; the family spec's "strip" lines are Lead · Design's to update (reported).
- RL22 yes in part: the review set has `h1_shift_held`, `h2_limiter_held` and the 96-frame `held_sequence` (main's `preview-export`); no low- or high-rpm car render.

## Review panel (2026-12-10, on `f1de0c83`; runs again on the fix-round-3 head)
Run by orch-liquid-glass. Reviewers, one per lead (`program/phases/07-cluster-factory/AGENTS.md`):
- design director: `hmi-design-director` (3A)
- HMI/UX lead: `hmi-ux-lead`
- research scout: `research-scout-lead`
- technical artist (TA): `tech-artist-lead`
- Rust systems lead: `rust-systems-lead`
- QA and release lead (QA): `qa-release-lead`

Checker: `review-panel-checker`.

Findings: `D:\FH6\dashes\vernier_loupe\review\panel_2026-12-10\` (seat1 to seat6 and `CHECKER.md`); summary `D:\FH6\dashes\vernier_loupe\review\PANEL.md`.

Result: 56 findings confirmed in whole or in part; nothing merged on `f1de0c83`. The rev-limiter, hardware and recreation findings were fixed in fix round 3 (section above), items 11, 15, 17 and 26 by Lead · Design's rulings; what stays in part is reported there with its reason.

## v1 final build (2026-12-08; superseded by the v2 sections above)
Render of record: `D:\FH6\dashes\vernier_loupe\renders\2026-12-08_final2\VernierLoupe\` (RTX 3070 Ti Laptop, `preview-export --cluster VernierLoupe`, release build on `D:\fh6-targets\slot-12`). It follows `d9290f95` (render `2026-12-08_final`, evidence `review\thread\final_2026-12-08\`) by one change: the 3× loupe tiles of that render showed a magnified major tick crossing its own micro label at idle ("1|0") and in drift ("7|0"), so the window's three tick lengths now scale together until the longest ends a quarter cap above the print (`loupe_tick_fit`, test `the_loupe_ticks_stop_short_of_the_micro_print`; the boards already drew them short). Tiles after: `review\thread\final2_2026-12-08\loupe_x3_sheet.png`. The fix2c measurements (`review\thread\fix2c_measure.txt`) hold for the rest: since then the code changed only the hood pods' radius (14 → 13.5), this tick length and doc comments. The live bench, OSD and logo checks below ran on `d9290f95` (the tick change draws the same rectangles shorter). Crops kept in `docs/handover-shots/cluster-vernier_loupe-{02_mid_cruise,03_redline_strobe,04_drift_braking,hood_03_redline_strobe}_crop.png` (from `final2`).

### GPU (3840×2160, every view the catalog lists, `final2`)
| State | Cockpit | Hood |
|---|---|---|
| 01 idle | 0.227 ms | 0.219 ms |
| 02 mid cruise | 0.230 ms | 0.221 ms |
| 03 redline strobe | 0.398 ms | 0.308 ms |
| 04 drift braking | 0.234 ms | 0.223 ms |

Sequence (60 frames): p50 0.234 ms, p99 0.399 ms (`d9290f95`: 0.233 / 0.398). Budget 0.5 ms: met everywhere.

### Live bench (2026-12-08 21:27–21:35 UTC, `mock-udp --scenario bmw_m4_cs --rate-hz 60`, `--bench-seconds 60`, reports `final_2026-12-08\live_bench_*.md`)
Baseline dash: `CarplayIsland` (catalog row still ☐, a scaffold). CPU per frame and receive-to-present, p50 / p99 (ms):

| Run | Frames | CPU per frame | Receive → present | Dash share (CPU p50 − scaffold) |
|---|---|---|---|---|
| VernierLoupe run 1 (60 s) | 6,154 (102.6 fps) | 0.728 / 1.256 (max 13.276) | 0.752 / 2.402 | +0.126 ms |
| CarplayIsland run 1 (60 s) | 6,343 (105.7 fps) | 0.602 / 1.449 | 0.591 / 1.921 | – |
| VernierLoupe run 2 (36.7 s) | 3,754 (102.3 fps) | 0.726 / 1.616 | 0.774 / 2.480 | +0.149 ms |
| CarplayIsland run 2 (60 s) | 6,436 (107.3 fps) | 0.577 / 0.792 | 0.561 / 1.947 | – |
| VernierLoupe parked (60 s) | 3,493 (58.2 fps) | 0.655 / 1.316; idle-dimmed frames 0.647 / 0.876 | 0.701 / 1.359 | +0.132 ms (dimmed frames) |
| CarplayIsland parked (60 s) | 5,963 (99.4 fps) | 0.542 / 0.791; idle-dimmed frames 0.515 / 0.725 | 0.554 / 1.750 | – |

- The dash's share is +0.126 to +0.149 ms active and +0.132 ms parked and dimmed, under the 0.3 ms limit. Receive-to-present p99 is under one display frame (8.33 ms) in every run: met.
- VernierLoupe run 2 stopped at 36.7 s on "quit requested by FH6_SteamLauncher" (`bench_VernierLoupe_2.log`): another thread's launcher on the same PC, not the dash; run 1 is the full 60 s.
- The app's CPU p99 is over 1 ms in both dashes' active runs (1.256–1.616 here, 1.449 for the scaffold): the host on a shared PC with other threads' builds running, which the scaffold shows too; reported to the coordinator, no shared code edited. The one 13.276 ms max (run 1) is a single frame; run 2's max is 2.560.
- Parked, VernierLoupe presented once per packet (3,493 frames for 3,493 packets): the dash is still when parked, so the host presents on new data only.

### OSD and logo zone
`preview-export --osd` (`renders\2026-12-08_osd\osd\`): the carousel lists 73 dashes (`01_cluster_carousel.png`, "4 / 73"), so the registry dash is in it. `--logo-zone Name` (`renders\2026-12-08_logo_Name\`) shows the custom name "TJX" in the logo zone, `--logo-zone Both` shows the car's brand over the name, and the default shows the brand (PORSCHE for the default car). Nothing in `draw()` names a brand, a font or a colour.

### Goldens (WSL lavapipe, `docs/goldens.md` command of `main` a0474407)
Log `review\thread\goldens_fix2.log`: `Compiling fh6-clusters` and `Finished` (18 m 19 s), `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, `test result: ok. 1 passed`; then, in the same WSL environment, two checks (`test result: ok`, 9.27 s and 9.09 s) and a rewrite reported "byte-identical on rewrite"; no `.actual.png`. The check runs capture the test's stdout, so their adapter line is not in the log; they ran in the same WSL root shell on llvmpipe, where a non-reference adapter renders without comparing and the write is refused (`tests/support/mod.rs` `golden_mode`). All 8 opened (`final_2026-12-08\goldens_sheet.png` and the 03 cockpit and hood 04 at full size): the loupe's lit label reads the readout (09 at 900, 52 at 5,200, 71 at 7,100, 86 at 8,680), the logo zone shows the golden harness's name "TJX". Committed in `d9290f95`.

Rewritten after the tick fix (log `review\thread\final2_2026-12-08\goldens.log`, 22:39–22:51 UTC): `Compiling fh6-clusters`, `Finished` (11 m 59 s), `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, `test result: ok. 1 passed`; check 1 and check 2 each `image goldens: Check on llvmpipe (...)` and `test result: ok. 1 passed` (run with `--nocapture`, so the adapter line is in the log this time); the rewrite `Write on llvmpipe`, "byte-identical on rewrite"; 0 `.actual.png`. The difference from `d9290f95`'s goldens is the loupe's ticks only (`01_idle` 114 px over dE 3, all in a 38×21 box at the loupe; `hood_04` 40 px; `final2_2026-12-08\golden_loupe_01.png`, before and after at 3×).

### Cloud spend of this thread (`Dash_Tools\cloud\spend.jsonl`)
`k56or8xawb146o` (2026-11-29, RTX 4090, 636 s) $0.157; `hauzrrutnp1gnl` (2026-11-30, RTX PRO 4500, 1,807 s) $0.361; `buu7vuth76dm8y` (2026-12-01, RTX PRO 4500, 1,626 s, the closing studio job that hit gpu-lock's 15 min limit) $0.325. Total $0.843. Each pod has an end time in the spend log (stopped by `asset-forge`). Runpod was closed on 2026-12-08; the studio was rebuilt on the local card under `gpu.lock`.

## v1 visual review (2026-12-08)
At the final build, with the fix2c measurements (same drawing code). DC lines were answered at the direction check (above); their answers here are for the final build.
- **V1** yes: the frozen expectations of 2026-11-29 (above) and, for the closing rounds, the direction check's change list and issue #107's 40 findings, both written before the fix rounds' renders.
- **V2** yes: the cold look of the direction check (above, written first, rejection patterns on named crops). At the closing round the cold reviewer did the cold read (V3).
- **V3** yes: the cold reviewer ran once at the direction check (seed 3117) and once at the closing round (seed 3131); its findings CR1–CR10 and the 3131 list are each in the fix rounds above, fixed or kept with the reason.
- **V4** yes: first "the 4 in its glass lens", second "118 MPH" (direction check; at 3131 it read the gear 8/8 first in its glance list).
- **V5** yes: blind read 3131 against `blind_key_3131.txt`: gear 8/8, speed 8/8 within 1, rpm zone 8/8, shift lights 8/8.
- **V6** no: gear 12.3–18.0:1 and speed 8.5–11.4:1 in all four states of both views (yes); rpm readout 5.2–6.9:1, fill 3.5–5.5:1 (graphic, 3:1), lit pods 4.5–7.7:1 (yes). The MPH unit (2.1:1) and the rail numerals (1.4–1.9:1) fail the blur gate; at 1:1 they are 4.8:1 at the static cap 0.19. Passing would take a level over the static cap (V11) or labels beyond their rank's size: reported (F15), not fixable without breaking V11. Resting pods (1.4:1) carry no data.
- **V7** yes: in the squint views the lit stages (4.5–7.7:1), the strobe's on phase and its fully dark off phase differ from each other and from idle (`fix2c\glance_*\*_squint.png`; the off phase has 0 lit pod pixels).
- **V8** yes: gear cap 146 / 112 px, speed 76 / 60, rpm readout 34, labels 22, the loupe's micro print 7.1 × 2.5 = 17.75 px (compile-time assert in `tests.rs`); hairline and ring strokes 1.5 px.
- **V9** yes: the flash map's areas 1–13 are the 13 pods; no digit flashes (the readout holds the ratcheted 8,690 on the limiter, label 86).
- **V10** no: the labels and the rail print fade first, but the fixed gear lens's rim reflection and key glint survive the squint as long as the numeral (F28 below).
- **V11** no: static structure p95 0.190 (yes) and static parts dimmer than the live data (yes). Over the cap, each named: areas 1 and 2 the gear lens's rim reflection (p95 0.355) and key glint (0.368); 3, 4 and 5 the speed bar's key glint and rim corners (0.844, 0.339, 0.288); 6–9 strokes the live digits share across the 54 pictures (rpm and gear numerals, live data). Areas 1–5 are the studio's strips mirrored in fixed lenses, the family's lighting (the pilot shows the same), swinging only with lateral G: reported (F28).
- **V12** no in one part: red only on the redline lane, the limiter fill and the slip ring's warning; in the `cvd` panels the slip ring reads by its width (4 px caution, 8 px warning) and the pods by count (yes). The product page's colour badge against the base-hue budget is the open family question F34: reported to the coordinator.
- **V13** no: "don't know" at both runs (a concept dash; the reviewer named the idea, "a raised magnifying lens over a reading", once shown the references). One run, cannot be changed afterwards; reported.
- **V14** yes: B1/B3 a separate clear round dome over the rail, matched; B2 ×2.5 at rest (tests assert m and the magnified spacing 2.5 × division ±4%), matched; B4 the same print at two sizes with a clean step at the lens edge, matched since fix round 2 (ticks outside at 1×, inside at their imaged positions at ×2.5, lit inside only; the rail numeral under the loupe gives way to the micro print "51 52 53"); bevel: one 1.5 px ring and the lamp's arc, matched; key frames: every pod lit at frame 27 (the data's shift point, a deliberate change from the frozen 29–30), strobe 27–41, gear change 42, whip smear 43–46.
- **V15** no: against `ref_03` the masses differ in both orders (a date window under a lens on a watch face, against a lens riding a rail); a deliberate concept arrangement, logged in `RESEARCH.md` §12–13.
- **V16** yes: `Cockpit · 02/03 fix round 1` (IDs in the README) match the render zone for zone (`final_2026-12-08\board_vs_render.png`, `board02_loupe_x2.png`), after both boards were brought to the final code on 2026-12-08: the fill 9 px, the loupe's micro print as rpm / 100 ("51 52 53", "86 87", the reading lit, at the code's cap and spacing), the bare-rail micro digits hidden (the code prints them only in the loupe window), the MPH unit beside the digits (exports `D:\FH6\dashes\vernier_loupe\boards\board_cockpit_0{2,3}_final.png`). The boards keep the learned power-band hatch, which review telemetry never shows. The render is richer than the board and the before.
- **V17** yes: at full frame every glass piece (gear lens, loupe, speed bar, G-lens, pods) reads as clear glass with a thin rim and one key glint upper left; the rail and lattice are the print under it.
- **V18** no in two checks: the glass checks of `references/materials.md` pass except the bodies' faint lift (median 0.002–0.0035, F27, the shared `studio_glass` ambient) and the fixed lenses' static rims (F28); both reported as shared or family items.
- **V19** yes: clear over black, bends what is behind it (the gear ×1.18, the loupe ×2.5), highlights move between 02 and 04 with lateral G, no glass on glass (the loupe's window is print drawn over the glass, not a second glass), rims 1–2 px scaled to each piece.
- **V20** yes: `stretch` 0 px outside every envelope plus 40 px, cockpit and hood, all four states (fix2c), corners off.
- **V21** yes: `motion` 0 stalls; the stages, strobe, gear and digits change on the data's frame; the carriage never runs past the data (test `through_the_review_sequence_the_reading_never_runs_past_the_data`).
- **V22** yes: worst 10° field 2,493 of 21,526 px² (yes), tallest 28 px (yes); the 13 pod areas each 3 on / 3 off. Others: 14, 16 and 17 (195 px) the G-lens and its rest mark travelling after the sequence's G step at frame 30; 15 (26 px at 2512,1563, 3 on / 3 off) the strobe's glow under pod 12. Rates 3–6 Hz and the one-second count: NOT ASSESSED (12 frames). Reduced flash breathes at 2 Hz (code).
- **V23** yes: frames 41–47 at 1:1 (`final_2026-12-08\gear_change.png`): 3 at 41, 4 from 42, no blank or doubled gear.
- **V24** yes: no spikes; frames 1–9 move as the glass grows in on show (`durations.materialize`, as in the pilot); the limiter frames change only with the strobe.
- **V25** yes: before (scaffold) against the final (`final_2026-12-08\before_after.png`, `diff_before\`): 32.6% of the envelope changed, the scaffold's placard is gone, nothing the scaffold did better is lost.
- **V26** yes: every golden opened (above); every difference from the previous goldens is this dash's own change (the committed ones were the scaffold's, then the fix-round renders).

## v1 closing checklist (2026-12-08)
Final build (the tick-fit commit; render `final2`). Yes or no with evidence.
1. yes: `mod.rs` reads no buttons (a search for `buttons`, `0x1000`–`0x8000`, `F000` finds nothing).
2. yes: no `todo!`, stub or stand-in value. `tire_combined_slip_*` and `torque` are not covered by the golden packets: marked unverified until the real-game check C, the G-lens rim falls back to body slip (RESEARCH §12).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs` or the recipe (search: none).
4. yes: the search finds `tracing::` only in `load_environment` (called from `new`) and `Box::new` only in `make`; `warm_frames_do_not_allocate` passes in `dash_gates` (line 13).
5. yes: the GPU table above; worst 0.398 ms (cockpit redline), sequence p99 0.399 ms.
6. yes: +0.126 / +0.149 ms active, +0.132 ms parked and dimmed (live bench above); the app's p99 over 1 ms shows in the scaffold too and is reported.
7. yes: rpm, speed and gear reach the screen on the frame; the carriage follows the data exactly and whips back on the token ribbon spring with no lead or overshoot (tests in `tests.rs`).
8. yes: the dash draws only from `draw()`; the host hides it (no path of its own).
9. yes: the branch's files against `main` are `.rs`, `.md` and `.png` only; bpy is in the recipe's strings.
10. yes: 21 commits on the branch, all `TJX <TJX@Ngage.com>`, 0 co-author trailers; no real name, user path or personal email in the dash's files, recipe or `ASSETS.md` (search).
11. yes: nothing copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes (2026-12-08, build lane, `review\thread\final_2026-12-08\gate13.txt`, head d9290f95 plus doc comments; after the tick fix: 21 unit tests pass, clippy `-D warnings` and rustfmt clean, `final2_2026-12-08\pipeline.log`): `cargo check -p fh6-clusters -p asset-forge`: `Finished` (3 m 17 s), no warning; `cargo test -p fh6-clusters vernier_loupe`: `test result: ok. 20 passed; 0 failed` (unit) and the golden test `1 passed` (card: renders without comparing); `cargo test -p fh6-clusters --test dash_gates`: `test result: ok. 10 passed; 0 failed` (56.38 s), `warm_frames_do_not_allocate`, `g5_hostile_telemetry_and_odd_targets_stay_finite`, `dashes_build_and_draw_without_assets` and `g2_g3_dashes_read_exactly_the_inputs_the_matrix_declares` among them; `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: `Finished` (2 m 27 s), no warning; `rustfmt --edition 2021 --check` on the dash's three files: clean (the gate's run flagged the newline style of `mod.rs` after a doc edit left mixed line endings; restored to the repository's `newline_style = "Windows"`, rustfmt then changes nothing).
14. yes: premultiplied linear through the kit; transparent is (0,0,0,0) (stretch: corners off).
15. yes: divisions and radii clamped (`max_rpm.max(1.0)`, `radius.max(1.0)`, `m.max(1.0)`), stroke widths from the table at 1.5 px or more; G5 in `dash_gates` passes with no repairs.
16. yes: `load_environment` falls back to the kit's analytic studio when the plate is missing (`dash_gates` runs every dash without assets and passes).
17. yes: MSDF text, tabular figures, the rail numerals and the speed follow `input.fonts.display`.
18. yes: no fill or backing box; off pixels transparent.
19. yes: no wall clock in `mod.rs` (search for `Instant`, `SystemTime`: none); goldens byte-identical on rewrite.
20. yes: colours from palette roles and tokens; no hex literal in `mod.rs`.
21. yes: `OpticalGlass` and the contact-magnifier image mapping of `optics.md` (the loupe window drawn at the imaged positions m·d).
22. yes: glance order gear, pods and speed, rail and loupe, labels in all four states (V6, V10's no is the static rim, not the order of the data).
23. yes: gear 12.3–18.0:1, speed 8.5–11.4:1, lit pods 4.5–7.7:1 in the cockpit composite and the 4K hood render.
24. yes: drawn round (1920, 1835) and (1920, 1760); 0 px outside either envelope; both views exist.
25. yes: `RESEARCH.md` names the Rolex Cyclops as the benchmark with sources (§1, §10, §11.2); each feature matched or a deliberate change (§12, §13); the seller's lens size relabelled Unconfirmed (F19).
26. yes: gear lens, loupe, speed bar, G-lens and pods are separate pieces in the `Geom` table, no backing panel.
27. yes: the Blender studio with the ComfyUI plate is the environment every glass piece reflects; no texture inside the glass (the family's rule).
28. yes: the strobe on the pods only, the gear change at 42 (V22, V23); pods dark until their stage; the free-roam fall-back has no dead boxes; static structure p95 0.190 (the fixed lenses' rims over the cap are V11's reported no).
29. yes: palette roles, the user's font, the logo zone from the frame input (Name and Both checked above); no literal in `draw()`.
30. yes: research, Penpot, ComfyUI, Blender; each later board change was followed by the studio pass it needed (fix round 1 and the 12-08 local rebuild).
31. yes: page `07 · VernierLoupe` (`93a2be9b-27c0-8018-8009-04e040aecffd`) with 4 states per view and the fix boards; IDs in the README and above.
32. yes: `loupe_studio_env.png` (Blender, seed 31301) with the ComfyUI plate (seed 31019) on its cyclorama, in `ASSETS.md` with recipe, seed, licence and master names.
33. yes: 4096 px octahedral runtime plate in git; masters in `D:\FH6\dashes\vernier_loupe\masters\` (six 4096 px EXR cube faces, `loupe_studio_env_master.png`, `optics_bench_plate_master.png`); `HISTORY.md` has the milestones to 12-08, `TASK.md` shows the state (updated at the merge).
34. yes: every render, golden and bench ran under `gpu-lock` (local, build) and held it only while it ran; the cloud jobs ran through `asset-forge`, each pod ended, spend $0.843 above. One no that cannot be undone: on 2026-12-01 a cloud job overran gpu-lock's 15 min limit (exit 5); its pod ended by itself after 27 min.
35. yes: the direction check (above) with the cold reviewer, the six-lead panel and the decision; no TJX words on this dash.
36. yes: `mockups/VernierLoupe/index.html` and `renders\2026-12-08_final\VernierLoupe\index.html` from `preview-export`.
37. yes: the live bench above (frames, receive-to-present, CPU per frame); the sequence shows no jitter (V21, V24).
38. yes: findings and yes/no only.
39. yes: V1–V26 above; the nos (V6, V10, V11, V12, V13, V15, V18) are each reported with the reason.
40. yes: the panel ran once on the final build (`## Review panel`). Lines 41 to 44 are no (AHP2, AHP8, AHP12; OOP4, OOP5, OOP6, OOP9; DGM1, DGM2, DGM14), and lines 22, 28, 30, 32, 34 and 39 above are corrected to no by the panel (`## Review panel`).

## v1 review findings (2026-12-01)
Each review skill ran once at the closing round (2026-12-01, one subagent for the four audits and `rust-review`); answers and findings are in "Closing reviews, round one" above, and every finding went into fix round 2 (F1–F40, above). The nos and where each went: `KPR8` (the plate's seam at u = 0.5) → F39, not fixed, a shared-code request; `AHP12` (the loupe's rings at 3×) → fixed in fix round 2 (one 1.5 px ring at its imaged place); `OOP2` (bloom past the envelope) → fixed (no pod or ring bloom; 0 px outside); `OOP5` (the gear lens's static key glint) → F28, reported; `OOP6` (hood parts with no backing over a white bonnet) → fixed with the legibility halo (alpha 0.55); `DGM2`, `DGM6`, `DGM8` and rust R1–R7 → into fix round 2 with the sign-off board's findings that cover the same parts (F1–F40 outcomes above); the code changes of that round include the `snap` path, the hoisted field radius, `is_multiple_of`, the private recipe constants, the logged `create_dir_all` errors and the masters path through `lane::masters_dir`. The panel's Rust and HMI seats re-check them on the final build.

## Before and after pair
Before: the scaffold (`renders\before_scaffold\02_mid_cruise_cockpit.png`, copied from the round-1 scratch folder). After: `renders\2026-12-08_final\VernierLoupe\02_mid_cruise_cockpit.png`. Sheet `final_2026-12-08\before_after.png`, diff `final_2026-12-08\diff_before\` (32.6% of the envelope changed, mean dE 7.75).

## Assets and masters
- Runtime (git): `assets/clusters/vernier_loupe/loupe_studio_env.png` (4096×4096 octahedral, 1,308 KB, rebuilt 2026-12-15) and its `ASSETS.md` with the 1:1 vetting.
- Masters: `D:\FH6\dashes\vernier_loupe\masters\`: `loupe_studio_{px,nx,py,ny,pz,nz}.exr` (4096 px, scene-linear), `loupe_studio_env_master.png` (16-bit), `optics_bench_plate_master.png` (4096×2048); the round-1 set is also in the Drive folder `FH6 WheelDash v2 - 4K Masters/vernier_loupe/`.

## Changes from the real display and from the brief
In `RESEARCH.md` §12 and §13: no ghost 8s; a flat-top speed bar instead of the half rod; micro print rpm / 100 ("52") under each 100 rpm tick; the rail runs out one loupe radius past the limiter; the ring lamp lit towards the key; one slip ring outside the G-lens; the loupe R 68 / 53 (not 80–90, F17); the shift lights at the data's shift point (frame 27, not the limiter's 29–30).

## Shared places touched
- `crates/fh6-clusters/src/common/mod.rs`: `VirtualLight::snap(g_lat)` and the private `azimuth_for` it shares with `update` (NaN guarded).
- `tools/asset-forge/src/hero/studio.rs` and `hero/mod.rs`: the glass-family studio helpers the recipe uses.
- `crates/fh6-kit` (`f143dd0f`, opt-in): the detail plane, `Painter::detail_plane(rect, density, f)` and `Refraction::Detail`. `f` draws into the plane's own target at up to 4 texels per pixel (at most 2048 texels a side, one plane a frame); optical glass with `Refraction::Detail` reads the plane inside its rectangle instead of the backdrop, so a ×3 lens shows fine print sharp. With no plane, or outside it, the glass refracts its own layers as before. The other dashes' goldens stayed byte-identical on WSL lavapipe. Documented in `docs/specs/optics.md` §4 and `docs/kit/README.md` §4.
- `crates/fh6-kit` (`6e763b91`): the cut-corner outline, `Outline::Chamfer` and `Piece::chamfer(rect, chamfer)`: a rectangle with its four corners cut at 45° (an octagon when the cut is large), its distance in `shape.rs` mirrored in `shape.wgsl`. The speed slab and the gear prism use it. Documented in `docs/specs/optics.md` §2 and `docs/kit/README.md` §4.

## Requests for shared code
- The panorama's seam repaint mask in `hero::studio::panorama` leaves a floor seam at u = 0.5 (F39, `KPR8`).
- The `studio_glass` ambient gives every glass body a faint lift (median 0.002–0.0035, F27).
- A family answer on the fixed lenses' static rim reflections (F28) and the base-hue badge (F34).
- One helper in `common/` for dimming an ink by its light to a static luminance: this dash's `dim_to` and `static_ink` in five other dashes (`amg_mbux_superscreen`, `gt7_cockpit_pro`, `gt7_hood_pro`, `liquid_glass`, `vision_spatial_glass`) do the same job in six copies, some with a fixed cap or a glass transmission as an extra input (panel 2026-12-10, item 55).

## What sibling dashes must know
- A magnifier's content reads sharp only when the window is drawn over the glass at the imaged positions (m·d) with the footprint masked under it; drawing the print under a strong dome folds it.
- A dome over a rounded rect folds along mitre lines: keep the bevel at or under the corner radius so the ridges lie on the flat top.
- `VirtualLight::snap` resets the light on a fresh show, so a dash that reappears does not swing in from its old lean.

## v1 panel (2026-12-09 morning, head 4bc8d6c1; superseded by the v2 redesign)
Run once on the final build (head 4bc8d6c1, render `renders\2026-12-08_final2`, copied into `mockups/VernierLoupe/`), 2026-12-09, after the usage hold ended (BRIEFING Update 9). The seats ran one at a time (pace mode, Update 10), each with the fixed brief of `references/panel.md`; then one checker. Full answers: `D:\FH6\dashes\vernier_loupe\review\panel_close\1_design_director.md` to `7_checker.md`.

Reviewers: the design director (`hmi-design-director`, hat 3A), the HMI/UX lead (`hmi-ux-lead`), the research scout (`research-scout-lead`), the technical artist (`tech-artist-lead`), the Rust systems and graphics lead (`rust-systems-lead`), QA (`qa-release-lead`), and the checker (`review-panel-checker`).

Answers in short (each seat's own lines):
- **Design director:** closing 22, 26, 27, 29, 31 (under 97%) yes; 28, 42, 43 no; V16, V17 yes; V10, V15, V18, V19 no; AHP1, 3, 4, 5, 8, 9, 10 yes, AHP2 and AHP12 no, AHP6, 7, 11 NOT ASSESSED; OOP1, 2, 3, 11 yes, OOP4 no; TV4 yes, TV1, TV2, TV3, TV5, TV6 no. 15 other findings.
- **HMI/UX:** closing 23, 24 yes; 22, 43, 44 no; V4, V5 (one run, 12-01), V7, V8, V9 yes; V6, V10, V11, V12 no; OOP10 yes, OOP5, OOP6 no; DGM3, DGM8 yes, DGM1, DGM2, DGM14 no; TV2, TV3, TV4, TV5 yes, TV1, TV6 no. 12 other findings (A–L).
- **Research scout:** closing 25, 42, 44 no; V16 yes, V13, V14, V15 no; AHP1, 3, 5, 9 yes, AHP2, AHP8 no, AHP11 NOT ASSESSED; DGM10 yes, DGM11 no, DGM15 NOT ASSESSED; TV3, TV4, TV5 yes, TV1, TV2, TV6 no. 12 other findings.
- **Technical artist:** closing 27, 33 yes; 30, 32, 41, 43 no; V17, V18 no; KPR1, 5, 6, 7, 9 yes, KPR4, KPR8 no; AHP12 no; OOP3, 7, 11 yes, OOP4 no; TV1, TV3, TV4, TV5 yes, TV2, TV6 no. 13 other findings.
- **Rust systems:** closing 1–20 yes (11 NOT ASSESSED, outside the repo), 21, 41, 43 no, 44 NOT ASSESSED; KPR5–7, 9 yes, KPR2, KPR3, KPR8 no; OOP10, 11 yes, OOP9 no; DGM4, 6, 7, 10, 11, 12, 14 yes, DGM15 NOT ASSESSED; TV2–TV5 yes, TV1, TV6 NOT ASSESSED. dash_gates 10 passed, clippy and rustfmt clean on the head. 14 other findings (F1–F14).
- **QA:** closing 5, 6 (p50), 13, 35–38 yes; 34, 39, 40–44 no; V21–V26 yes (V24's sentence wrong); OOP9 no; DGM4–7, 9, 11, 12, 13 yes, DGM14 no, DGM15 NOT ASSESSED; TV2–TV5 yes, TV1, TV6 NOT ASSESSED. dash_gates 10 passed; workspace fmt failed on `tools/asset-forge/src/hero/mod.rs`. 10 other findings (F1–F10).
- **Checker:** 60 findings plus the TV lines checked; all confirmed or confirmed in part except five sub-claims (DD other 1's "§13 does not list it", SC other 3's AGENTS.md part, RS's DGM14 yes, HMI H as this dash's defect, RS F12's "fifth copy"). No finding of its own.

Confirmed findings (checker numbering) and what was done:

| # | Finding (seats) | Done |
|---|---|---|
| 22 | The loupe's label plus vernier line read 90–100 rpm high at x95–x99 (RS) | **fixed**: `vernier_line` takes the same rounding to 10 rpm as `reading_label`; the test now steps every 1 rpm |
| 23 | OSD close could replay a gear morph and whip from the dyno's values (HMI, QA) | **fixed in part**: the first race frame after `race_on` rises snaps gear, carriage and light; no unit test (it needs a device; dash_gates builds and drives it). Gear 10 still never rendered: reported |
| 5 | Rail stub past the loupe at the limiter (DD, HMI) | **fixed**: the hairline ends `RAIL_TUCK` 8 px inside the loupe's radius |
| 6 | Whip smear printed the figures three times (DD, SC, RS) | **fixed**: ticks and rail line smear in three exposures; the micro print is drawn once, sharp, at the centre exposure |
| 26 | Stale zone table, fold text, ring text, FIELD_SHARE claim, misplaced `vernier_line` doc, README's half rod (DD, HMI, SC, RS) | **fixed** in `mod.rs` and `README.md`; RESEARCH §12.3 (`backlash`, `StrobeClock`) reported |
| 44 | Workspace fmt: `hero/mod.rs` working copy LF (QA) | **fixed** (CRLF working copy, no content change) |
| 48 | `TASK.md` line 26 held a TAB and a form feed in a path (TA) | **fixed** |
| 3 | The swell is drawn as an even m·d resize, not the traced pincushion and fold | **reported**; the module doc now says so |
| 1 | The lit label is clipped at the swell, and on the hood the window shows the unlit "87" (DD, HMI, SC) | **reported, design**: the hood loupe (R 53) cannot hold the label at ×3.13; needs the larger loupe of a new board |
| 2, 4, 8, 9, 10 | The loupe's image is painted over the glass on a black mask; lens-in-lens rings and a painted limiter ring; magnified reading smaller than the rail print; glint over the glass; lit reading 3.0–3.6:1 (DD, HMI, SC, TA, RS) | **reported, design**: the hero needs a redesign (the image refracted from a magnified target, a kit request; one lit reading of cap ≥ 30 px) |
| 11, 12, 13, 14 | Fixed-lens rims and glints over the static cap (the 0.12 g claim of F28 is false: state 04 is −0.96 g); speed bar a framed button with a lifted body; glass bodies not black; lit pods flat with straight sides (DD, HMI, TA) | **reported, design and family** (F27, F28) |
| 15 | The lower row repeats the pilot (all seats under TV5) | **reported, design** (F17) |
| 7, 16–21, 24, 25, 27–30 | Shift ring lingers 0.125 s; hood pods and "G" outside the halo; foot halos past the hood envelope; hand-rolled halo (KPR3); parts in the scrim feather; logo in Both mode about 12 px cap; pods 26–27 px; `Strip` duplicates `StrobeClock` (KPR2); no-assets lamp an even ring; band lost on a view switch; `dim_to` like `static_ink`; font revert; matrix row missing the band's inputs | **reported** (the no-assets lamp arc's azimuth against `VirtualLight::angle` is under 97% and needs a no-assets render) |
| 31–36 | Plate seams (u = 0.5 and x ≈ 3887) and ceiling panels; plate not visible; plate regenerated without fresh vetting; ledger lines; stale round-1 masters; two copies of the studio helpers (TA, RS) | **reported** (asset round of the redesign) |
| 37–43, 45–47 | Closing 30, 34, 39 answered yes wrongly; lines 41–44 missing; no parked GPU time (OOP9); p99 explanation; evidence path and SHAs; head behind `main`; unexplained 30/15/12 Hz pixels in the pod areas; V24's sentence (QA, TA, RS) | **reported**; the closing answers are corrected by this section: lines 22, 28, 30, 32, 34, 39 and 41–44 are **no**, line 40 is this section |
| 49–60 | RESEARCH: sibling claim (PorscheAnalog's magnified wedge, EdoKiriko), pod thresholds unsourced, synthetic bounce constant, hatch never rendered, fill departure unlogged, stale source lists, Koppany label, merged row; cold-reviewer "Don't know"; V15 masses; F34 badges; only two final boards exported (SC, DD, HMI) | **reported** |

TV lines: TV4 yes from every seat; TV1, TV2, TV3, TV6 no from the design seats, confirmed (in part where the comparison is judgment); TV5's core idea is the dash's own, with the pilot's lower row.

Merge: **held.** Rule 16 would allow a merge with these nos reported, but TJX's bar of 2026-12-08 ("New hardware images we want best of the best", on AmgOneF1) holds a dash whose panel leaves visible hardware and material gaps reported; here the hero itself (TV3), the lower row (TV5) and the 2027 read (TV6) are those gaps. The coordinator decides between a redesign (a new board with the loupe as the largest piece and its image refracted, then a new panel) and a merge with the gaps reported.

## Work log
- 2026-11-29: research §11, Penpot board, bespoke assets (cloud), module and 12 unit tests, before render (scaffold), frozen expectations, dash_gates (all pass but G2/G3 before the matrix row; row updated in 91350b0). Paused twice for usage pacing.
- 2026-11-30: Penpot hood boards moved to the code's table (rail −134, pods −206, loupe R 52, speed (−440, 50), G (460, 50), logo and rpm ±755); first build rendered on the RTX card; dash_gates 10 passed; direction check with the cold reviewer and the six-lead panel plus checker; decision: go with changes.
- 2026-11-30: fix round 1 (boards, code aa58cea, merge of `origin/main`), studio on the cloud lane (plate seed 31019 at 0.12, dimmer ring lamp and horizon ring; pod `hauzrrutnp1gnl`, RTX PRO 4500, 30 min 7 s, $0.361 for this thread (corrected 2026-12-08 from the spend log); $11.78 of the $50 budget spent after it), round-1 masters on Drive (`FH6 WheelDash v2 - 4K Masters/vernier_loupe/`, 8 files as listed in the dash's `ASSETS.md`; local copies in `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\masters_round1\`), re-render and re-check; the first build's review set is kept in `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\first_build_mockups\`.
- 2026-12-01 to 2026-12-08: closing reviews round one, the sign-off board (issue #107), fix round 2, the studio rebuilt locally, goldens on WSL lavapipe, the final render, live bench and OSD check (sections above).
- **Next step:** the six-lead panel and checker after 2026-12-09 13:00 UTC, then the merge by rule 16.
