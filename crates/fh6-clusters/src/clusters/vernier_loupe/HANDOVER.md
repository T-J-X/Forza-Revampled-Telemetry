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
GPU per state: cockpit 0.183 / 0.191 / 0.512 / 0.279 ms, hood 0.143 / 0.145 / 0.517 / 0.237 ms (idle, mid cruise, redline strobe, drift braking); sequence p50 0.278, p99 0.515 ms. `dash_gates` 10 passed (`E:\fh6-scratch\vernier_loupe\dash_gates_second.txt`), G2/G3 included.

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

### Measurements (`E:\fh6-scratch\vernier_loupe\dc_measure.txt`, images in `mockups/VernierLoupe/review/`)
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
Seats: Design director (`hmi-design-director`, 3A), HMI/UX (`hmi-ux-lead`), Research scout (`research-scout-lead`), Technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`), QA (`qa-release-lead`); checker `review-panel-checker`. Full answers: `E:\fh6-scratch\vernier_loupe\panel_dc\1_design_director.md` to `6_qa.md`; their images in `mockups/VernierLoupe/review/panel_dc/`.
- TV lines: TV1 no (DD, HMI, Scout, TA, QA), TV2 no (DD, Scout) / yes (HMI, TA, Rust, QA), TV3 yes (all), TV4 yes (all), TV5 no (DD, Scout) / yes (HMI, TA, Rust, QA), TV6 no (DD, HMI, Scout, TA, QA; Rust not assessed).
- Checker, 60 items. Confirmed: rpm readout "0" (all six); loupe content not shaped to its field; numeral hidden under the loupe; limiter ring as a lilac cap; lens-in-lens ring and dark outline; vernier past the rail and envelope; vernier comb as stray marks; hatch never in review; speed digits over the pill rims; no ghost 8s; unit and numerals 4.2:1; numerals ignore the user's font; static gear-lens ring p95 0.341; fused pod bar outside the envelope (light includes its lit rim, not only bloom); strip glass deforms after the upshift; strobe dark phase at 20%; shift state dimmer than the stage before; small lit cores; pods lit at frame 27; carriage ahead of the data at f20 (~145 rpm) and past it at f45; backlash plus spring defeat the 10 rpm least count; GPU over 0.5 ms; rustfmt fails; no check/test/clippy/fmt output; gear not snapped on re-show; band lost on a view switch; thin tests; matrix omits the band's inputs; "offset confirmed at check C" wrong; reuse claims wrong or duplicated; docs against code; sibling check incomplete; code written before the studio finished; no Drive masters list, Penpot IDs, cloud spend in the handover; reference sheet mislabelled; scaffold goldens; golden-lane rule conflict; product page base-hue budget; refracted fragments in the gear lens bevel (also in the pilot).
- Confirmed in part: loupe changes every frame (only 30–33); whip smear pops (follow the spring's velocity, not the threshold); pod order unsourced (the shared ShiftLights rule); G-lens dots flash (the lens is travelling after the G step); lattice on the scrim feather (at its start); stray "aH" fragment (inside the outline; refraction of the MPH unit consistent, under 97%); plate lettering (exists, reach into the render not shown).
- Not confirmed: the backlash as the cause of the limiter change; the 1↔3 tap switch as the cause; out-of-envelope light as bloom only; four bloom layers as the GPU cause.
- Checker's own: the carriage is not clamped to max rpm, so the vernier reads above the limiter in frames 27–31 while the loupe is pinned (simulation, under 97%).
- What was done: every confirmed item goes into the change list above; nothing fixed yet.

## Work log
- 2026-11-29: research §11, Penpot board, bespoke assets (cloud), module and 12 unit tests, before render (scaffold), frozen expectations, dash_gates (all pass but G2/G3 before the matrix row; row updated in 91350b0). Paused twice for usage pacing.
- 2026-11-30: Penpot hood boards moved to the code's table (rail −134, pods −206, loupe R 52, speed (−440, 50), G (460, 50), logo and rpm ±755); first build rendered on the RTX card; dash_gates 10 passed; direction check with the cold reviewer and the six-lead panel plus checker; decision: go with changes.
- **Next step:** fix round 1 by the change list above, Penpot boards first (loupe field and numeral, lower half, pods), then code, then re-render and re-check what each fix touched.
