# HANDOVER: Dash · FaradayMandala (catalog row 73)

Build #73, catalog row 73, Abstract, target `concept`, Fluid / Generative family, cockpit. Branch `claude/project-thread-hqrmcu`, draft PR T-J-X/Forza-Revampled-Telemetry#25.

## Exit criteria (copied from `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`)
- The introduction was posted, and the thread is not archived.
- `RESEARCH.md` is written, with sources, five-golden benchmark notes, and the `kit-and-prebuild-reuse-gate` inventory (`KPR1`–`KPR5`).
- The design board is the Penpot page `07 · <Name>` with 4 states per view; its page and board IDs are in your `README.md` and in the handover. The HTML page alone is not enough.
- At least one bespoke ComfyUI asset and one bespoke Blender asset are in `assets/clusters/<snake_name>/`, used in the cluster, each with an `ASSETS.md` row (recipe, seed, licence and the master's file name), and the before and after pair is in the handover. The 4K masters are in `D:\FH6\dashes\<snake_name>\masters\` (the Drive folder when the disk was absent), and the boards, review sets and research sources are in that dash folder's `boards\`, `renders\` and `research\`.
- The dash's `HISTORY.md` and `TASK.md` are current at the merge.
- The module is complete, with no TODOs, and goldens pass.
- 4K renders plus the 60-frame sequence and the product page are in `mockups/<Name>/`.
- The live bench report is in the handover, and the GPU time under 0.5 ms from `preview-export` is recorded.
- The direction check was posted and self-reviewed to a go (with any changes done), and its findings are in the handover, with TJX's words quoted where TJX answered.
- Every line of the closing review (including lines 41–44 and `docs/DESIGN_BAR.md` rules) is yes (or `NOT ASSESSED` where a part does not apply), or a line that could not be fixed afterwards is reported in the handover, in the thread and to the coordinator.
- The visual review (`fh6-visual-review`, V1 to V26) and the three quality-bar audit skills (`automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, zero scores) are in the handover, each line with its evidence.
- The six-lead review panel ran on the final build before the merge, and its findings and what was done are under `## Review panel` in the handover.
- The handover is written, the dash is merged into `main` by this thread (AGENTS.md rule 16) with `MERGED` posted in the thread and the chain thread, and the product page and the completed checklist are posted in the thread.
- A draft pull request has been open since your branch's first push (AGENTS.md rule 17).

## Frozen expectations (direction check, written 2026-11-29 before the first render was opened)

**Rank order (all four states):** 1. the gear numeral (left, cap 190) and the shift-lamp row (top, 11 lamps); 2. the speed (right, cap 100); 3. the lit arc of the lamp band round the dish; 4. the liquid metal's contours inside the dish; 5. the chrome lip, the scale numerals, the response label, the unit and the logo.

**Benchmark feature inventory (a laboratory Faraday-wave photograph, RESEARCH.md §1), with tolerances:**

| # | Feature | Expected in the render | Tolerance |
|---|---|---|---|
| B1 | An axisymmetric ring of lamps round the dish, camera on axis | a continuous lit band concentric with the dish, R 222..238 | centre within 2 px of (0, 0) local; radius within 3 px |
| B2 | Reflected light, not height: bright only where the slope mirrors a lamp | the metal is black except thin contours and the key light's glints | lit share of the dish ≤ 20% in every state; 0% at idle |
| B3 | Phase-locked (frozen) pattern | the pattern is still from frame to frame except where rpm, throttle or the limiter drift change it | no frame-to-frame change in the dish at a steady state |
| B4 | A crystal of light: squares, hexagons, quasi-patterns | 02_mid_cruise reads as a hexagonal lattice; 03 and 04 read as a twelve-fold quasi-pattern (03 disordered by the drift) | symmetry recognisable at 1:1 on the dish crop |

**Geometry (Geom table, board):** dish Ø406 at (0,0) with a chrome lip to R 216; band 270° from 7:30 clockwise; numerals 0..8 at R 266; 11 lamps Ø28 pitch 70 at y −306; gear at (−500, −20); speed at (500, −10). Tolerance: 3 px against the board for every zone.

**Waves per state (RESEARCH.md §11.1):** cells across the dish 2.1 (idle, flat), 7.9, 11.3, 9.8; lit share about 0, 6.8%, 13.2%, 7.8% (the board's optics study; ±50% accepted, since the kit's shading differs from the study).

**Key frames:** the limiter is reached at sequence frame 29 or 30; the lamp strobe runs 30–41 and only the lamp row strobes; the gear change is at frame 42 (3rd → 4th): flat-mirror moment within 5 frames of it, then the new pattern regrowing from the rim over about 21 frames.

**TJX's rejection patterns to check against named crops:** (a) nothing like the benchmark (here: a Faraday-wave photograph); (b) faint textures on vector shapes, materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel; (d) flat modern widgets instead of "2027 future"; (e) murky, tinted or frosted glass (the metal must read as a clear mirror, not a grey disc).

## Direction check (build v5, head 4b130b5, rendered on the RTX 3070 Ti under gpu-lock)

### Cold description (written before opening the board, the notes or the references)
On the cockpit composite the cluster sits in the black steering-column gap. The eye goes first to the large white "4" on the left, then to the round dish in the middle, then to "118" and "MPH" on the right. The dish is a disc of dark mirror holding a hexagonal lattice of glossy domes; thin bright arcs sit on the domes' upper-left flanks, and a pale blue-white band of light runs round its rim from 7:30 to about 1 o'clock, with grey numerals 0 to 8 outside it. Above the dish, eleven small grey domed lamp caps stand in a row, unlit. Under the gear, "87 Hz · 4 CYL" in small grey type; under the speed, a grey wordmark. The dish's chrome lip and the lamp caps read as lit physical objects; the numerals and labels read as flat type. The mirror and luminance views show the same order of masses: gear and dish brightest, speed next.

### Premortem (assume TJX rejected it)
Likeliest reason: the dish reads as a decorative pattern rather than a live instrument, or the dish outshines the gear. Rejection patterns against named crops:
- (a) nothing like the benchmark: compared at step 5 against the Kudrolli & Gollub plates (R1–R3);
- (b) faint textures on vectors: the Blender lip, channel, diffuser and lamp caps are full-strength plates (`review/cold_02.png`), and the metal is the kit's live optics, not a texture;
- (c) slab or backing panel: none; gear, dish, lamps and speed float apart on black (`states_v3.png`);
- (d) flat modern widgets: the gear and speed are plain type over black, as the family asks; the dish is the hero;
- (e) murky glass: not a glass dash; the metal is a clear mirror (idle is a black mirror, `01_idle_crop.png`).

### Measurements (visual-review, CPU)
- `glance` (cockpit composites): gear 14.3:1 idle, 19.3:1 cruise, 19.3:1 limiter, 19.2:1 drift (needs 7:1): yes; speed 9.0, 10.5, 10.4, 9.5 (needs 4.5:1): yes; lit lamps 4.8:1 (limiter) and 5.1:1 (drift) as a graphic (needs 3:1): yes. Unlit lamps 2.0:1 are the dark state and carry no information.
- `flash --frames 30-41`: only the 11 lamps flash, 10 Hz, 3 on / 3 off on every lamp; worst 10° field 2,626 px² of 21,526: yes; tallest flashing area 28 px of 42: yes. (Build v4 showed the dish flashing at 30 Hz on the limiter bounce; fixed in v5 by a 60 rpm backlash on the surface's rpm and the shift colour on the limiter cue's ease.)
- `static` (four states): static structure p95 at or below 0.19: yes; dimmer than the live data: yes.
- `motion`: idle frames 6–9 still: yes; stalls 0; 2 spikes to check (the gear change at 42 and the 4th-gear pull).
- `stretch`: the earlier lamp bloom haze (v3) is gone with the bloom layer; corners off: yes.
- GPU (RTX 3070 Ti, 4K): 01 0.138 ms, 02 0.215 ms, 03 0.226 ms, 04 0.222 ms; sequence p50 0.222 ms, p99 0.225 ms.

### Fix rounds before the check (first build to v5)
1. v1: the gear's Exo 2 MSDF showed a notch at the "4" crossbar, and the kit loads only the variable font's 400 instance, so 800 was unreachable: the gear moved to Saira Condensed 700 (house display face). Kit request: variable-font instances.
2. Closed (v16): `RingLight::soft` gives the band its falloff (`f21e5cbb`).
3. v4/v5: the lamp bloom layer's halo (49 px tall flashing area) replaced by a tight glow; the limiter's per-frame flips fixed (see flash above).

### Cold reviewer (once, packet `mockups/blind/7319/`, logo zone masked)
- Five-second test: noticed first the dish's pattern, second the gear "4", third the speed. **V4: yes** (the gear is among the first two), with the finding that the dish pulled the eye before the gear (rank 4 over rank 1).
- Unprompted recognition: "don't know". **V13: no** for a concept dash benchmarked against the laboratory Faraday-wave photograph: the reviewer did not name it unprompted. Reported as a line that cannot be fixed afterwards; see the fixes below for what changes the read.
- Blind glance read (seed 7319, key `mockups/FaradayMandala/review/blind_key_7319.txt`): gear 8 of 8 right; speed within 1 on 8 of 8; rpm zone 8 of 8 right; shift lights as each frame shows them (dark, partly lit, all lit on frame 35). **V5: yes.**
- Step 4 (R1–R3, both orders): "different" both ways for all three: the reviewer read them as pages of a paper, not a car display; it noted the shared round dish of light patterns on dark and R1's hexagonal lattice against A's hook-shaped cells.
- Findings and what is done:
  1. The dish is the brightest and busiest thing and reads as tiled wallpaper of hooks: accepted; the key light is lowered (elevation 66°, share 0.2) and the ring dimmed so the dish sits under the gear.
  2. Hard cut of the blobs at the bezel: noted; the lip's chamfer meets the metal at R 203 as a real wall does.
  3. Hard black rectangle at the lower right of A.png: not this dash: it lies at local x 670–760, outside the hardware plate's frame (x ±380); it is the cockpit composite's backdrop and scrim, a shared tool.
  4. The response label is small and grey: by design, rank 5 (a micro-label); kept.
  5. Flat mid-grey disc with blobs only at the rim (glances 02, 04, 05): accepted: the regrowth front leaves the centre flat, and the high key light's GGX tail lit that flat metal grey. Fixed by the lower key (point 1).
  6. Arc pink-red at about 6 (frame 45) but pale at about 7 (frame 55): accepted: the shift colour followed the limiter cue's ease, which lingers after the limiter. Fixed: the colour now follows the held rpm (60 rpm backlash) against the shift rpm, so it neither flickers on the bounce nor lingers.
  7. Shift lights fill from both ends inwards: the house's `common::ShiftLights` behaviour (tokens `motion.shiftLights`); kept.
  8. No red zone on the scale: accepted: a thin shift-coloured redline arc outside the band from the shift rpm to the max rpm.
  9. Speed digits thin next to the heavy gear: the family's light speed face (contrast 9–10.5:1 at the glance gate); kept.
  10. The lone "0" sits right of centre over "MPH": the tabular three-cell field; kept.
  11. The lip reads as a plain drawn ring at composite scale: checked with the technical artist's seat.

### Build v7 after the cold reviewer's fixes (head a0eb0b82, RTX 3070 Ti under gpu-lock)
- v6 (the fixes above) left the dish clipped: p95 1.0 in 02 and 04, the contours pure white hooks, and at the limiter the orange ring overexposed into yellow (`review/v6/dish_1to1.png`). Cause: the kit scales a `RingLight` by the metal's `env_gain` like the rest of the environment (`paint.rs`, `RingLight` doc; `optics.md` §7), and with the studio map that gain is 16, so `RING_RADIANCE` 0.8 ran at 12.8. Fixed in the dash: the ring's radiance is divided by the metal's own `env_gain` (no kit change).
- v7 measurements (`review/v7/`): dish p95 0.57 cruise, 0.38 limiter, 0.59 drift (gear 0.92): the dish sits under the gear; the limiter contours are in the shift colour (hues 0–60°, no yellow). `glance`: gear 14.3 / 19.3 / 19.3 / 19.2:1, speed 9.0 / 10.5 / 10.4 / 9.5:1, lit lamps 4.9 and 5.3:1: yes. `flash --frames 30-41`: only the lamps, tallest 28 px of 42: yes. `static`: p95 ≤ 0.2 and dimmer than the live data: yes. `motion`: idle still, 0 stalls, 1 spike (the 4th-gear pull). `stretch`: every non-black pixel is an intended element or its glow: yes. GPU 0.139 / 0.214 / 0.226 / 0.221 ms; sequence p99 0.225 ms.

### Direction-check panel (v7, code a0eb0b82, head cc2c1e05)
Six seats and the checker ran once each, on unchanged briefs (`fh6-visual-review` `references/panel.md`): design director (`hmi-design-director`, 3C hat), HMI/UX (`hmi-ux-lead`), research scout (`research-scout-lead`), technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`), QA (`qa-release-lead`), checker (`review-panel-checker`). A first launch was cut off by a network outage (ECONNREFUSED on every chat) before any seat answered, and the same briefs were started again. All seats confirmed TV3 (real optics), TV4 (telemetry drives its own moments) and TV5 (its own idea). TV1 and TV6 were no from the design director and the technical artist (grey metal, grey hardware), and TV2 was yes with the grey-disc exception. The checker confirmed nearly every finding and confirmed a few in part (the σ value, the logo sizes, the doc mismatches, the collar, the second gear change, the 04 rosette, V15 both ways). It did not confirm one: the f42 lamps over the new gear are at 8,600 rpm, above the shift point, so they show live data. It added one of its own (the gear change cuts the dish to flat in one frame).

**Decision: go with changes.** The idea, the physics and the optics hold. The surface, the hardware materials and the lamp states need a fix round before the build-and-verify step. The fix round is a new review point for the closing panel, not a second direction-check panel.

What is done with each confirmed finding (fix round 1, in this order):
- **Code, the dash only:** (1) key light armed by the slope actually drawn (×|sign| × regrowth coverage), so flat metal is black (cold finding 5, reopened); (2) the gear change: G1 flip first, then the regrowth from the rim, so the old pattern fades through flat instead of cutting (checker's own finding; G1 made visible); (3) resume guard (`RESUME_DT` 0.09, as the siblings) and gear change by gear value, not float equality; a second change starts from the shown sign; (4) `animating()` uses the target `update` uses; (5) at and over the shift rpm the key and the band drop so the lamp row leads (rank order at the limiter, glints under the gear); the key share lowers so the contours carry the light; (6) the lamp strobe's off phase goes dark, reduced flash keeps the house breath (DGM7), and the red and shift stages are lifted to the green stage's luminance (DGM8); (7) "CYL" is drawn only when the count comes from the packet or the user's setting, else the readout shows the Hz alone, and NumCylinders is named unverified here; the Hz digits are live ink; (8) gear and speed in to x ±400 (about 8° off the centreline instead of 10°); the logo zone 320 × 56; the hood transform kept inside the hood envelope, with a test; (9) the setting is parsed once per config change; `const` assert on the wave count; a fixed phase offset so the ordered twelve-fold state is not a centred rosette; rustfmt.
- **Tests:** the envelope tests made strict (no always-true clause, the plate's lit bounds, the collar), gear "10" measured against the scale and the envelope, `update` state tests through a no-GPU frame (flip and regrowth, resume, onset hysteresis, backlash, reduced flash, `animating()` settling), forcing per engine kind for what the code supports.
- **Assets (cloud lane, Penpot first):** the lamp caps re-rendered as smoked PMMA (near black with a crisp key catchlight), the lip top polished chrome with a strip light so it carries a streak and a catch line, the diffuser a translucent rough dielectric instead of `mat::leather`, a new frost checked at 1:1 before Blender (or a procedural grain if it fails again), the redline arc printed in the plate, masters at 16 bits, the ledger's master paths corrected; the swing plates crossfaded to the nearest render so a cap never shows two highlights; the lit lamp drawn inside 0.85 r so the cap's highlight stays on top; the band's halo clipped outside the lip.
- **Records (RESEARCH and handover):** departures added to §6: the ring lit as the rpm arc (open hooks), the periodic lattice with no defects, the lamp and band colours from the palette (the board's warm white #FFDDA8 is a palette choice, not a literal), the braking moment K1 dropped (`rpm_rate` not read), EV idea E1 dropped (an EV shows Hz only), the gear on Saira Condensed 700 (the kit loads only Exo 2's 400 instance; kit request); RESEARCH §4 L1's strobe line and §7's override wording corrected; the sibling check extended to KaleidoscopeMirror, GoldenAngle and HyperbolicTiles; the five-golden notes and the KPR walk added late, reported as late; the `/mnt/project-files` figures reported as lost (a cloud path; the tables stay); the masters, board IDs, cloud spend and real test output added here; the motion spike line corrected (frame 10, idle to 3rd).
- **Kept, with the reason:** the contours' hard edge is the kit's ring band (box-filtered over the footprint); a falloff across the ring is a kit request, not a dash change. The recipe's own `render` copies cached masters to the Drive folder, which `Scene::render` does not; kept and reported. Four prebuild files are unused; listed for the coordinator (shared prebuild). The lamp row and the dish stay one plate (the lamps' place is fixed by the board). `static_ink`, the rpm backlash and the resume guard are copied in several dashes; a `common/` request goes to the coordinator. σ 0.534 is the brief's value (RESEARCH:57). The gear stays off the dish: a still zone for a centred gear would take two thirds of a Ø406 dish (RESEARCH §11.1), which the envelope forces.
- **For the coordinator (shared files):** `CLUSTER_PROMPT.md:246` still says RTX card goldens; the catalog brief cites Edwards & Fauve as 1993 (JFM 278 is 1994).

**Abstract orchestrator's milestone review (orch-abstract, v7, `D:\FH6\orchestrators\abstract\2026-12-01_FaradayMandala_findings.md`):** (1) the layout leaves the brief for the shared skeleton: kept off the dish for the envelope reason above, gear and speed brought in to ±400; (2) the hook in every cell: the open-hook ring is now a recorded departure, and the lower key lets the contours carry the light; (3) the regular lattice and the key's lateral-G swing hard to see: the fixed phase offset breaks the rosette, and the swing is checked at 1:1 on the fix-round render; (4) "4 CYL" under a flat-six's logo: the fallback (see fix 7); (5) the flash audit covers only the lamp row: yes (v7 flash).

Reports: the seats' and the checker's full answers are kept with the review images (`mockups/FaradayMandala/review/panel_dc/`).

### Design sign-off board (issue #109, on the v7 render; 45 confirmed findings)
TJX's board (2026-12-01) reviewed v7 once (cold reviewer, design director, HMI/UX, research scout, technical artist, checker): "DESIGN SIGN-OFF FaradayMandala: no". What is done with each finding, at fix round 2 (`0fb451c2`, v11):
- **Fixed by fix round 1 or 2:** F2 and F3 together (the band at one luminance, 0.287 below and 0.288 at the shift rpm, under the lamp cores' 0.79; the key steps down at the shift rpm), F5 and F6 (half-thousand ticks, the "RPM ×1000" legend, the lamps' zone arc in the stage colour from the onset to the shift rpm, the redline 8 px wide, all under the static cap), F7 (the unit centred on the drawn digits), F8 (the count left-aligned in one cell), F9 (logo zone 320 × 56), F18 (flat metal median 0.0033; key armed by the drawn slope, roughness 0.015), F24 (the band's leading end feathered over 1.2°, its halo narrowed), F25, F26, F27 and F29 (plate re-rendered: smoked lenses, spun chrome lip under a strip light, procedural opal, p95 0.186-0.188), F28 (a catchlight on every lit lens), F30 (the lamp row 4 px lower, its glow inside y −320), F31 (flip through flat, then regrowth), F32 (regrowth 0.25 s), F35 (strobe off phase dark), F36 (renders from commits, the head in each render log), F38 (the response shown only with a known count: with the default, Hz would restate the revs), F12, F13, F15, F16 and F17 (logged in RESEARCH: the gear face, the palette colour, the lamp stages L3, the extended sibling check, the late five-golden note), F43 (the ledger names the Drive's real folder), F44 (the threshold figure flagged as disputed).
- **Being finished at the close:** F37 (goldens: the WSL lavapipe pipeline ran on v10, written once, checked twice, rewritten byte-identical; they are written again on the final build), F11 (TV1 and TV6: the closing panel answers them on the final build), F4 (gear and speed at x −430 / 440, about 8.6° off the centreline at 0.9 m; nearer would put a "10" over the scale).
- **Kept, with the reason:** F1 for the unit "MPH" and the legend (2.4:1 and 1.4:1 at the blur gate): they are static parts under the 0.20 static cap, which caps a thin label at about 4.8:1 at 1:1 and less after the blur; the live response readout passes (4.9-5.1:1); a rule conflict reported to the coordinator. F10 and F19 (open hooks, identical cells): the ring is lit over the rpm arc by design (RESEARCH §6, 7), the lattice is periodic (§6, 8); the lower key now lets the contours carry the light. F14 (lit Ø22 in a Ø28 cap, so the cap's rim and catchlight show). F20, F21 (the contours' hard edge and the clipped glint pinpoints): a falloff across the `RingLight`'s width is a kit request. F22 (idle reads off): by design, a still dish is a black mirror (the benchmark's black). F23 (cells end at the lip's contact line, as a liquid meets a wall). F33 (broken twelve-fold arcs are the top band's signature, RESEARCH L1). F34 (the gear's entry motion is the house's `HeroGear`; a `common/` question for the coordinator). F39, F40 (none; shared speed strokes in `static`). F41 (the recipe's `render` copies cached masters, which `Scene::render` does not). F42 (four prebuild files unused, listed for the coordinator). F45 (figures lost, reported).

### Design sign-off board, re-check of v12 (2026-12-08, issue #109) and fix round 3 (v13)
The board checked v12 (`de266e53`) once: "DESIGN SIGN-OFF FaradayMandala: no"; 20 findings ticked done (F3, F7, F18, F26, F27, F30, F35, F36, F37, F38 fixed; F12-F16, F22, F39-F42 logged), 23 open, and one regression, R1 ("MPH" jumped 44 px from 99 to 100 mph). Its full answer: `D:\FH6\dashes\faraday_mandala\review\recheck_de266e53\recheck.md`. Fix round 3 (board first; `00a23a45`, merged with `main` and the kit's glass change `0eaa43c1` at `08558637`; v13 in `D:\FH6\dashes\faraday_mandala\renders\2026-12-08_v13_round3\`, measurements in `review\v13\`):
- **Fixed:** R1 (the unit is right-aligned to the digits' fixed right edge, so it never moves); F2 (the band at luminance 0.20 with its core no longer lifted, the key share 0.05 and 0.15 of it from the shift rpm: at the limiter the lamps lead the band at the blur gate, 0.230 against 0.207); F10 (fewer and smaller glints); F28 (the lamp glow σ 1.2); F32 (regrowth 0.15 s); F9 (a square emblem: the render with `--car 398`, the Toyota emblem and wordmark, fits the 320 × 56 zone, `review\v13\toyota_logo_2x.png`); F17 (the reference pages R1 to R8 listed in RESEARCH); F44 (the threshold is 0.32 g in the source's corrected arXiv v3; RESEARCH corrected); F45 (the dead figure links removed).
- **Better but still under the bar, kept with the reason:** F1, F5 and F6 (the unit 2.5:1, the legend 2.0:1 and the redline 2.6:1 at the blur gate, after the larger caps and widths): static parts under the 0.20 static cap cannot reach 4.5:1 or 3:1 at the blur gate as thin marks; the rule conflict is reported to the coordinator. F21 (glint pinpoints still reach 1.0 at the limiter, far smaller than before): a falloff across the ring and a glint clamp are kit requests.
- **Kept as before, with the reasons above:** F4, F10/F19 (open hooks and a periodic lattice, departures 7 and 8), F20, F23, F24 (the band is not modulated by the plate), F25 and F29 together (a brighter rim breaks the static cap; the static check passes on p95, its peaks are the chrome's catchlights), F31 (the old pattern fades through flat and the new one regrows from the rim; a front draining the old pattern inward is a different G2), F34 (the house's `HeroGear`), F43 (the hardware masters are 2× the runtime plate's 760 × 560 px, a 4096 px master of that plate would add nothing).
GPU on the new kit: 0.164 / 0.200 / 0.210 / 0.250 ms for the four states, sequence p99 0.210 ms (the glass blur adds about 0.035 ms). Flash: only the lamps, tallest 26 px. Static p95 at or under 0.2; motion: idle still, no stalls.

## Frozen expectations (closing review, written 2026-12-08 before the final render at the closing head was opened)

These carry the direction check's expectations forward; the changes below were logged in the fix rounds (round 1, the board's #109 findings and its re-check) before this render, each with its reason in the work log, and none is edited after it.

**Rank order (all four states):** unchanged: 1. gear (cap 190) and the 11-lamp row; 2. speed (cap 100); 3. the lit arc of the lamp band; 4. the metal's contours; 5. lip, scale ticks and numerals, the zone arc, the redline, the legend, the unit, the response label and the logo.

**Geometry, changed since the direction check (logged):** gear at (−430, −20) and speed at (440, −10) (round 1: closer to the dish); lamps Ø22 at y −302 (board re-check, F2); the response label at (−430, 132), shown only with a known cylinder count; the logo zone 320 × 56 at (280..600, 154..210); the unit right-aligned to the speed's last digit (R1); half-thousand ticks R 242..249; the zone arc from the onset stage to the shift rpm; a redline R 247, 12 px wide; the legend "RPM ×1000" at (−232, 222). Tolerance 3 px against the board.

**Light:** the flat metal is near black (median under 0.01); the dish's p95 under the gear's in every state; at the limiter the lamp row is brighter than the band (lamps lead); static parts p95 ≤ 0.20.

**Thresholds (measured, not judged):** gear ≥ 7:1 and speed ≥ 4.5:1 in all four states on the cockpit composite; lit lamps ≥ 3:1; GPU p99 < 0.5 ms; only the lamp row flashes in frames 30–41, with equal whole-frame phases.

**Key frames:** limiter at frame 29 or 30, strobe 30–41 on the lamps only; gear change at 42: the flip through flat lasts at most 5 frames (0.08 s), the new gear's numeral is drawn from the first frame after the data changes, and the regrowth from the rim ends within 9 frames (0.15 s).

**Rejection patterns checked against named crops:** (a)–(e) as at the direction check, plus the design sign-off board's open lines (#109 re-check: R1 unit placement, F2/F10 band and glints, F5/F6 redline and zone, F28 lamp glow).

## First closing review (v13, `ec93d29c`; held)

The fixed checklist of `CLUSTER_PROMPT.md`, walked on the final build (`ec93d29c`, render `mockups/FaradayMandala/` of 2026-12-08). Each line yes or no, with its evidence; the lines that cannot be fixed afterwards are reported here, in the thread and to the coordinator.

**A. Hard rules**
1. yes: no button mask in the module (`grep 0x[1248]000|0xF000|buttons` over the dash's `.rs`: no hit).
2. yes: every input is live telemetry or a setting (rpm, max and idle rpm, throttle, gear, speed, lateral G, `num_cylinders`, `FaradayMandalaCylinders`); `num_cylinders` is decoded at 228 but not in the golden packets (all 0), so the dash shows the count only when it is known and falls back to the setting or the default (RESEARCH.md §7).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs`, `physics.rs`, `hardware.rs` (grep).
4. yes: the allocation search finds `Box::new` only in `make`, `collect`/`format!` only in tests, `tracing` only in the setup-time asset loader; `warm_frames_do_not_allocate` passes in `dash_gates` (line 13).
5. Closed in part: `CLUSTER_PROMPT.md` step 7 already says lavapipe goldens only. Still open: the catalog brief cites Edwards & Fauve as 1993 (JFM 278 is 1994).
6. Closed: `docs/goldens.md` already says to run the goldens as root in WSL.
7. yes: rpm, speed and gear reach the screen in the frame; the band uses the token spring. The held rpm (a 60 rpm backlash) drives the surface's wavelength, the lit arc of the band, the rpm digits (in 50 rpm steps) and the Hz readout, so the limiter's bounce moves none of them; the shift colour of the band and ring turns on the shift lamps' own threshold (fix round 4).
8. yes: the cluster draws only when the host calls it; no path of its own.
9. yes: no non-Rust source added; bpy lives in `recipes/faraday_mandala.rs` as strings.
10. yes: every commit on the branch by TJX with no trailer; no real name, personal path or email, legacy-build or retired design-tool mention in the dash's tracked files (`git grep`), RESEARCH.md links included.
11. yes: nothing copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: `cargo test -p fh6-clusters --lib faraday_mandala`: 27 passed, 1 ignored; `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: clean; `rustfmt --check` on the dash and the recipe: clean; `cargo check -p fh6-clusters -p asset-forge`: finished, exit 0; `cargo test -p fh6-clusters --test dash_gates`: 10 passed, 0 failed (59 s; G2, G3, G5, warm frames, no assets); `cargo test -p asset-forge faraday_mandala`: 4 passed (2026-12-08, at `ec93d29c`).

**B. Rendering laws**
14. yes: premultiplied linear colours (`Color`), no double alpha; transparent is `(0,0,0,0)`.
15. yes: fixed widths and radii are constants of 2 px or more and computed ones are clamped (`max(1.0)`, `mod.rs` 689 and 912); `max_rpm` guarded (`max(idle + 1)`, `screen_wavenumber` returns 0 with no range); G5 in `dash_gates`.
16. yes: each plate lookup has a fallback (`hardware.rs`), loaded once in `new()`.
17. yes: MSDF text; `TabularSpeed`; the gear and speed follow `input.fonts.display`.
18. yes: off pixels black; no full-canvas fill (`stretch`).
19. yes: no wall clock; state in `&mut self`; goldens checked twice without a rewrite (`3d1209b7`).
20. yes: colours from the palette roles (lamp stages, shift, key) and tokens; no hex in `draw()`.
21. yes: the metal and the ring light are `optics.md` §7's; no new effect.

**C. Design**
22. yes: gear and lamps, then speed, then the band, then the metal, then the labels, in all four states (glance ladder, V10); the dish's p95 under the gear's.
23. yes: gear 14.3–19.3:1, speed 9.0–10.5:1, lit lamps 4.9–5.3:1 on the cockpit composites.
24. yes: drawn round (1920, 1835), inside 1440×560 (tests and `stretch`); cockpit is the only view the catalog lists.
25. yes: RESEARCH.md §1 names the benchmark (Kudrolli & Gollub 1996, Physica D 97, the Faraday-wave photographs), R1–R8; each recognisable feature matched or a departure (§6).
26. yes: gear, dish, lamps, speed and logo are separate `Geom` zones floating on black; no backing panel.
27. yes: the Blender plate (lip, channel, opal, lenses) reads at full frame; no ComfyUI asset ships (line 32).
28. yes: the strobe on the lamps only and the gear-change flip in `sequence/`; lamps dark until their stage; no race panel; static p95 ≤ 0.190.
29. yes: palette roles, the user's font and the logo zone from the frame input (`LogoStyle`); no literal colour, font or brand in `draw()`; AMG and Retro rules do not apply.

**D. Workflow and assets**
30. no, cannot be fixed afterwards: RESEARCH.md, the Penpot page, then Blender were in order, and every later board change was followed by a Blender pass; but the ComfyUI frost was retired at fix round 1, so the last asset passes had no ComfyUI step. Reported.
31. yes: Penpot page `07 · FaradayMandala`, four state boards and the notes board, IDs in `README.md` (cockpit only).
32. no: one bespoke Blender asset ships (the plates); the bespoke ComfyUI asset (the opal frost, seed 73211) failed its 1:1 check and was retired, so none ships. Reported; the procedural opal replaced it (KPR8).
33. yes: the plates are 1:1 at 4K (760×560 of the 4K frame, rendered at 2 px per 4K px); the runtime PNGs in git, the 16-bit masters in `D:\FH6\dashes\faraday_mandala\masters\`; HISTORY.md has every milestone and TASK.md the state at the merge.
34. yes: every render, golden and bench through `gpu-lock` (local, build lanes); the Blender plates on the cloud lane through `asset-forge` while Runpod was open (until 2026-12-08): $1.379 over four runs, two of them stopped by the pod's watchdog rather than by `cloud down`; fix round 4's plate runs on the PC's 3070 Ti (local lane).
35. yes: the direction check posted with the v7 render, decision "go with changes", each finding and what was done in `## Direction check`; TJX gave no words on this dash (the board's are quoted there).
36. yes: `mockups/FaradayMandala/index.html`, written by `preview-export` at the closing head.
37. yes: the 60 s bench with `mock-udp` (5,465 frames; receive → present p50 0.683 ms, p99 2.131 ms; CPU p50 0.648 ms); the sequence shows no jitter (`motion`).
38. yes: findings and yes/no only.
39. yes: V1–V26 under `## Visual review`; V5 and V13 are no from the one run, reported.
40. no: the closing panel ran (`## Review panel`); its confirmed findings are held for fix round 4 (TJX, 2026-12-08: no merge with hardware gaps reported).

**E. Visual quality bar and reuse**
41. no, cannot be fixed afterwards: the five goldens and the reuse inventory were written late (RESEARCH.md §4 note), after the board; the 1:1 vetting of the ComfyUI frost happened and rejected it. Reported.
42. AHP1–AHP12 under `## Review findings`: AHP2 no (recognition), AHP1 no (late, line 41); the rest yes or NOT ASSESSED.
43. OOP1–OOP11: OOP9 no (no parked GPU number; a tool request); the rest yes or NOT ASSESSED.
44. DGM1–DGM15: DGM2 no (static labels at the blur gate, the rule conflict), DGM3 no (rpm zone 5 of 8); the rest yes.

## Visual review (closing review, final build at `ec93d29c`, rendered on the RTX 3070 Ti under gpu-lock)

Render: `preview-export --cluster FaradayMandala` at the closing head (code unchanged in its drawing since v13; the only code change after v13 moves the onset hysteresis into `stands()`, a refactor the goldens confirm). GPU 0.164 / 0.199 / 0.210 / 0.249 ms for the four states, sequence p50 0.207 ms, p99 0.209 ms. Review images: `mockups/FaradayMandala/review/close/` (git-ignored; kept on `D:\FH6\dashes\faraday_mandala\review\close\`); handover shots `docs/handover-shots/cluster-faraday_mandala-*.png`.

### Cold description (closing render, before the board, notes or references were opened)
The cluster sits in the black binnacle under the windscreen. The eye goes first to the bold white "4" on the left, then to the round dish, then to "118" with "MPH" under it on the right. Eleven small dark glossy domes stand in a row above the dish, unlit. The dish is black mirror holding a hexagonal lattice of dark domes, each with a pale blue-grey hook of light on its upper-left flank and a small white glint. A pale grey band runs round the rim from 0 to about 4.9 (×1000), over a darker grey channel; grey ticks and numerals 0 to 8 stand outside it, an amber arc from about 6.6 to 8 and a short red-orange mark at 8. "RPM ×1000" sits under the 0 in small grey type; a grey wordmark under "MPH". The chrome lip and the lamp domes read as lit objects; the numerals and labels as flat type. In the mirror and luminance views the order of masses is the same: gear and speed brightest, then the dish's hooks and the band.

**Premortem (assume TJX rejected it):** the likeliest reason is that the dish still reads as a repeated pattern of identical hooks (a wallpaper) next to plain type, rather than a 2027 instrument. Against named crops: (a) nothing like the benchmark: `mockups/blind/8462/R1.png`–`R3.png` beside `A.png` (the reviewer saw the same hexagon cells); (b) faint textures on vectors: none, the plate is a full-strength Cycles render and the metal is live optics (`review/close/band_f50.png`); (c) slab or backing panel: none, the pieces float on black (`review/close/cockpit_crop.png`); (d) flat modern widgets: the gear and speed are plain type over black, the family's choice; the dish and its hardware carry the look; (e) murky glass: not a glass dash; the flat metal is black (idle, `01_idle_crop.png`).

### Cold reviewer (once, packet `mockups/blind/8462/`, logo zone 280,154,320,56 masked)
- Five-second test: "first the gear "4", second the patterned round dial, third the speed "118"".
- Unprompted recognition: "don't know".
- Blind read (seed 8462, key `mockups/FaradayMandala/review/blind_key_8462.txt`): gear 8 of 8 right; speed within 1 on 8 of 8; shift lights as each frame shows them on 8 of 8 (frames 32 and 37 are the strobe's off phase: lamp-row p95 0.032 against 0.18–0.54 when lit); rpm zone right on 5 of 8: frames 52, 46 and 50 (74–79%, zone mid) were read "high", and the reviewer wrote that it "could not see where the grey rpm fill ended" and called them high "mainly because the shift lights were on".
- R1–R3 both orders: "different" both ways (pages of a paper, no gear or speed); "the hexagon cells in R1 (a) and R3 Fig. 6 look like the hexagon cells inside A's dial".
- Findings and what is done:
  1. The grey rpm fill on a grey channel: its end is hard to find at a glance (glances 01, 02, 04, 05, 06). Not fixed: at 1:1 the band is 0.199 against the unlit channel's 0.023 (`probe`, frame 50) and passes 3:1 at the blur gate (3.5:1), but it is a neutral arc beside a chrome lip of similar tone. A colour or brightness change of the band is a board-first change after the last review point; reported (V5 below).
  2. Limiter frames: ring all orange-red while the lamps are dark: the strobe's off phase (3 on / 3 off); the hardware behaviour, kept.
  3. The busy dish is the largest bright thing and "carries no labelled reading": the dish is rank 4 and carries the revs and throttle by its physics; its p95 sits under the gear's in every state (v13: 0.52 cruise against 0.92). Kept; the gear is still noticed first.
  4. "RPM ×1000", the numerals 0–8 and "MPH" small and grey: static parts under the 0.20 static cap (the reported rule conflict, F1).
  5. Unlit lamps drawn as glossy grey beads: the plate's smoked PMMA caps (rendered hardware, p95 0.03 unlit); kept by design (tjx-verdicts: rendered hardware over flat UI).
  6. Redline easy to miss: 2.0:1 at the blur gate, static, under the cap (F5, F6 reported).
  7. Thin faint ticks; numerals at uneven distances from the ring: the numerals sit on R 266 from the dish centre; the band ends at 0 and 8 so the visual gap differs. Kept.
  8. Speed weight lighter than the gear: the family's light speed face (9.0–10.5:1). Kept.
  9. Cluster fills only the lower centre: the cockpit anchor (1920, 1835) and envelope; correct.

### Measurements (visual-review, CPU)
- `glance` (cockpit composites, `review/close/glance/`): gear 14.3 / 19.3 / 19.3 / 19.2:1 (needs 7): yes; speed 9.0 / 10.5 / 10.4 / 9.5:1 (needs 4.5): yes; lit lamps 5.3:1 (limiter) and 4.9:1 (drift) (needs 3): yes; band 2.0:1 at idle (the band holds only 900 rpm, 7%) and 3.5:1 in the other three (needs 3): yes from cruise on; unit "MPH" 2.1 / 2.5 / 5.5 / 2.5:1, legend 2.0:1, redline 1.8–2.0:1 (static, under the cap): no (the reported rule conflict).
- `flash --frames 30-41` (`review/close/flash/`): only the 11 lamp areas flash, each 10 Hz, 3 on / 3 off; worst 10° field 2,597 px² of 21,526: yes; tallest 26 px of 42: yes; 3–6 Hz and the one-second count NOT ASSESSED (12 frames).
- `motion` (`review/close/motion/`): idle frames 6–9 still: yes; stalls 0; one spike at frame 10, the throttle crossing the onset (the waves stand): intended.
- `static` (`review/close/static/`): every static area p95 ≤ 0.190: yes; dimmer than the live data: yes.
- `stretch` (`review/close/stretch*/`): 0 px not off outside the envelope plus 40 px; corners 100% off; no rectangle edge or banding seen.
- `cvd` (`review/close/cvd/`): the stages read by position and count (lamps from both ends inwards), the limiter by the strobe; the band by brightness.
- Gear change (`review/close/gear_40_50.png`): "3" on 40–41, "4" from frame 42, the frame the data changes; no blank or doubled frame.

### Checklist (V1–V26)
1. V1 yes: the closing expectations were frozen above, before this render (`## Frozen expectations (closing review)`).
2. V2 yes: cold description, mirror and luminance (`review/close/mirror.png`, `review/close/cvd/02_mid_cruise_cockpit_luminance.png`) written before the notes, board and references; premortem (a)–(e) against named crops.
3. V3 yes: one `cold-reviewer`, packet `mockups/blind/8462/`, each finding recorded above.
4. V4 yes: the gear was noticed first.
5. V5 no: gear 8/8, speed 8/8, lights 8/8, but the rpm zone 5/8 (three 74–79% frames read "high"). One run, not repeated; reported as a line that cannot be fixed afterwards; the band's contrast against its channel is the cause named above.
6. V6 yes for gear (14.3–19.3:1), speed (9.0–10.5:1), lit lamps (4.9–5.3:1) and the band head (3.5:1 from cruise on); no for the static labels and redline (unit 2.1–2.5:1, legend 2.0:1, redline 2.0:1), the 0.20 static cap against 4.5:1 / 3:1 at the blur gate: reported to the coordinator.
7. V7 yes: in the squint views the lamp stages (dark, partly lit, all lit) and the strobe's on and off frames differ (`review/close/glance/*_squint.png`; v13 `squint_lamps.png`).
8. V8 yes: gear cap 190 px (≥ 40), speed cap 100, response label 20 (when shown), scale numerals cap 26, legend cap 16 and unit cap 32 are static labels; all ≥ 17.7 px except the legend (16 px, a static label, not a dynamic readout).
9. V9 yes: the flash map marks no digits.
10. V10 yes: glance to squint, the labels and lip go first, then the dish, then the speed; the gear and lit lamps last (`review/close/glance/`).
11. V11 yes: static p95 ≤ 0.190 in every area, dimmer than the live data.
12. V12 yes: red only at the redline mark and the limiter stage; the product page's badges within budget; each stage readable by position or count in every `cvd` panel.
13. V13 no: "don't know" (as at the direction check). Not fully blind (section 8). The hexagon cells were matched to R1 and R3 once the references were shown.
14. V14 yes: the frozen inventory B1–B4 measured: B1 band centred (0,0) R 222–238 (Geom; plate render); B2 flat metal median 0.0033, lit share ≤ 20% (v10/v13 `probe`); B3 idle frames still (`motion`); B4 hexagonal lattice at cruise, twelve-fold at the limiter (`review/close/band_f50.png`, v13 `lattice.png`). Geometry against the closing table: matched within 3 px (the `Geom` table is the board's).
15. V15 yes: blurred to the same coarse level, R1 and the render both show a round dish of light cells on black with a ring of light (direction check `v15_coarse_*.png`; unchanged layout since).
16. V16 yes: the board exports (`D:\FH6\dashes\faraday_mandala\boards\board_0{1..4}_*.png`) against the render: every zone in place; the render is richer (rendered lip, lenses and opal against the board's flat shapes).
17. V17 yes: chrome lip (polished with a strip streak), smoked PMMA lenses in black chrome collars, opal diffuser, liquid metal mirror: each nameable on the composite.
18. V18 yes for the parts this dash has (metal: one key, highlights follow the slope; chrome; dielectric lenses; no glass, no leather, no fabric); the 3× macros of the lip, lenses and diffuser are in fix round 1 (`review/v10/plate0_*_3x.png`).
19. V19 NOT ASSESSED: no glass on this dash.
20. V20 yes: 0 px outside the envelope plus 40 px; corners off; no edge, haze or banding.
21. V21 yes: the stages, strobe, gear and digits change on the data's frame; the band trails by the rpm spring only; no stall.
22. V22 yes: 11 areas, each 3 on / 3 off, worst field and strip height yes; no other flashing area.
23. V23 yes: the new gear on frame 42, no blank or doubled frame, the flip (0.08 s) and regrowth (0.15 s) inside 9 frames.
24. V24 yes: every change explained: the onset spike at frame 10, the flip and regrowth at 42–45, the pulls.
25. V25 yes: the before (`mockups/_before/FaradayMandala/02_mid_cruise.png`, the scaffold) was a labelled placeholder with no instrument; gone. What the before did better: it showed the rpm as digits ("5200"); the dash reads the revs on the band and the scale instead, and the cold reviewer's zone misses (V5) show that read is weaker. Reported, not hidden (`docs/handover-shots/cluster-faraday_mandala-before_after.png`).
26. V26 yes: the four goldens opened after the v13 write (`3d1209b7`); every difference from the v11 goldens is fix round 3 and the kit's mirrored-plane fix.

### What the review set could not show
Refraction (no glass); the full one-second flash count and 3–6 Hz flashing (12-frame hold); reduced-flash mode (not rendered; judged from the code: the 2 Hz breath and the flip fading without a sign jump, `under_reduced_flash_the_flip_fades_and_keeps_its_sign`); the show transition; night and day panel brightness; the board overlay is from Penpot's PNG export at board size, not a 3840×2160 frame.

## Review findings (v13, superseded by the later closing reviews and panels; kept as the record)

Each skill run once at this review point, findings and yes / no / NOT ASSESSED only.

### kit-and-prebuild-reuse-gate (KPR1–KPR9)
- KPR1 yes: `prebuild/manifest.json` and its README listed in RESEARCH.md §5 (library parts).
- KPR2 yes: `OpticalGlass::metal(Conductor::mercury())`, `StandingWaves`, `RingLight`, `Painter::number`, MSDF text, springs, the studio env (RESEARCH.md §4 kit inventory and §5; `mod.rs` imports).
- KPR3 yes: `common::ShiftLights`, `LimiterCue`, `TabularSpeed`, `HeroGear` and `VirtualLight` (`mod.rs` lines 46–49), the shared logo zone; no `housing` (none on the real object).
- KPR4 yes: the recipe uses `hero` `Scene`, `Rig`, `Mat`, `Part`, `Light::strip` (`recipes/faraday_mandala.rs`).
- KPR5 yes: departures 1–12 in RESEARCH.md §6; no new optical effect (the metal and ring light are the kit's, `optics.md` §7).
- KPR6 yes: each plate lookup has a procedural branch (`hardware.rs` `load` → fallback, "drawing the fallback"); `dash_gates` passes without assets (10 passed, `## Closing review` line 13).
- KPR7 no: four prebuild files are not loaded (the chrome and mercury matcaps, the env band, the Fresnel table); only `liquid_metal_studio_env.png` is. They are the shared prebuild set of the liquid-metal family, so the dash does not delete them; listed for the coordinator.
- KPR8 yes: the ComfyUI opal frost failed its 1:1 check (seam cross, fabric folds) and was retired; the hardware plates checked at 1:1 and 3× (`review/v10/plate0_*`): no seam, no fringe on the straight-alpha edges.
- KPR9 yes: no SDXL texture ships; the retired frost's prompt named the raw material only (recipe history, `ASSETS.md` note).

### automotive-hardware-parity (AHP1–AHP12)
- AHP1 yes, late: the five goldens and the Drive references were inspected (RESEARCH.md §4, "Five golden benchmarks and the kit inventory"), but after the board, not before it; reported (closing line 41).
- AHP2 no: the cold reviewer did not name the benchmark unprompted ("don't know"); the coarse sheets match (V15).
- AHP3 yes: dish Ø406, band R 222–238 over 270°, 11 lamps pitch 70; deliberate departures from the brief's Ø760 logged (RESEARCH.md §11).
- AHP4 yes: the chrome lip, smoked lenses, opal and liquid metal read as real materials on the composite (V17).
- AHP5 yes: tabular speed (`Painter::number`), Saira Condensed gear, `input.fonts.display` honoured.
- AHP6 NOT ASSESSED: not an AMG MBUX dash. AHP7 NOT ASSESSED: not a Retro dash.
- AHP8 yes: lamps dark until their stage, the strobe from the limiter frame, the band's shift colour at the shift rpm (`flash`, the key frames).
- AHP9 yes: no race or lap slots; the response label hides without a known cylinder count, so nothing shows a guessed value.
- AHP10 yes with a finding: the before's failure (a placeholder) is gone; its rpm digits are lost (V25).
- AHP11 yes: every piece inside the 1440×560 envelope (`every_piece_stays_inside_the_cockpit_envelope`, `the_plate_frame_is_inside_the_envelope`); the logo zone 320×56 holds a square emblem (Toyota 398, v13 `toyota_logo_2x.png`); no power readout.
- AHP12 yes: 3× macros of the lip, lenses and diffuser (fix round 1): crisp joins, centred collars.

### optical-oled-physics-audit (OOP1–OOP11)
- OOP1 yes: the static ink and lamp stages use `Color::intensity` / `lift` (`static_ink`, `at_luminance`), not low alpha.
- OOP2 yes: `stretch` 0 px outside; corners off; no glow box edge.
- OOP3 yes: the key light's GGX glints are small and roll off (roughness 0.015); the plate's strip streak is soft.
- OOP4 NOT ASSESSED: no optical glass.
- OOP5 yes: static p95 ≤ 0.190, no cyan static parts.
- OOP6 NOT ASSESSED: cockpit view only.
- OOP7 yes: no dark fringe or pale ring at 3× on the plate edges.
- OOP8 yes: no bloom layer; the lamp glow (σ 1.2) decays to zero (`stretch`).
- OOP9 no: the parked and dimmed CPU cost is measured (0.036 ms over the scaffold on dimmed frames), but `preview-export` has no parked state, so the parked GPU time is not measured; the idle state (0.164 ms) is the nearest. Reported.
- OOP10 yes: no free-roam static indicator (no fuel ring, no race panel).
- OOP11 yes: no translucent bezel over clear; the dash has no housing toggle (none on the real object).

### driver-glance-and-motion-audit (DGM1–DGM15)
- DGM1 yes: the blur ladder fades in reverse rank order (V10).
- DGM2 no: gear, speed, lamps and band pass; the static labels and redline fail at the blur gate (V6), the reported conflict.
- DGM3 no: the blind read's rpm zone 5 of 8 (V5).
- DGM4 yes: the lamps and strobe engage on the frame the data reaches them.
- DGM5 yes: V23.
- DGM6 yes: V22.
- DGM7 yes: the strobe is `common::ShiftLights` on its own clock; reduced flash gives a 2 Hz breath; the metal never flashes (backlash 60 rpm; `motion`).
- DGM8 yes: V12.
- DGM9 yes: V24.
- DGM10 yes: ρ, σ, h, the dispersion relation and the threshold (0.32 g, arXiv v3 §II) from primary sources, RESEARCH.md §2 and §13.
- DGM11 yes: `preflight_engines_each_climb_to_the_cap` (4-cyl, V8, V12, 2-rotor, EV), `m3_zoom_lands_the_cap_on_each_cars_max_rpm`, `num_cylinders_zero_uses_the_setting`; sibling check in RESEARCH.md §6 (not a Chladni plate, not the oil slick, not the ferrofluid crown).
- DGM12 yes: no per-view buffers; the plates load once in `new()` and the hood view only scales the layout.
- DGM13 yes: goldens written and checked on WSL lavapipe (`3d1209b7`), never on the card; no `*.actual.png` staged.
- DGM14 yes: `a_resume_replays_no_gear_change`; the lamps follow the new gear's rpm on frame 42.
- DGM15 yes: pre-flight charts in RESEARCH.md §4.1 (the engine table); progress posts at each milestone.

### Second opinions (run once in this context)
- `design:design-critique` (full frame, cockpit crop, glance zones, states sheet; context: a concept cluster benchmarked against a Faraday-wave photograph, the bar of CLUSTER_PROMPT.md and the Fluid / Generative family spec): the dish and its hardware carry a distinctive physical idea and stay under the gear; the weak points are the neutral band that does not separate from the chrome lip at a glance, the static labels below the blur-gate threshold, and gear and speed as plain type, which the family allows but which reads less "2027" than the dish.
- `design:accessibility-review` (1.4.3, 1.4.11, 1.4.1, 2.3.1, motion): gear and speed pass 1.4.3; lit lamps and the band head pass 1.4.11; the unit, legend and redline do not at the blur gate (the conflict); colour is backed by position and count (1.4.1); the strobe passes 2.3.1 for what 12 frames show, with a reduced-flash mode in code; no motion without data (idle still).
- `rust-review` (with `rust-skills`) on `mod.rs`, `physics.rs`, `hardware.rs`, `tests.rs` and the recipe: no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; no allocation in `update`/`draw` (the only `Box::new` is `make`, the only `collect`/`format!` are in tests, `tracing` only in the setup-time loader); `#[must_use]` on the pure physics; the onset hysteresis now a named pure function with a test. Finding kept for `common/`: `static_ink`, the backlash and the resume guard repeat what siblings write.

## First closing panel (v13, held for fix round 4)
Closing panel on the v13 build (code `ec93d29c`, head `31642394`), run once on the unchanged brief of `fh6-visual-review` `references/panel.md`, 2026-12-08. Reviewers: design director (`hmi-design-director`, 3C hat), HMI/UX (`hmi-ux-lead`), research scout (`research-scout-lead`), technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`), QA (`qa-release-lead`); checker (`review-panel-checker`). Reports: `D:\FH6\dashes\faraday_mandala\review\close\panel\` (`seat1_design_director.md` to `seat6_qa.md`, `checker.md`).

Where seats disagreed, the checker settled it: V15 yes (seat 3), V16 no (seat 1: the board's gear sits 28 px off the render's, the board still shows "86.7 Hz · 4 cyl"), AHP12 no (seat 1: the redline is a flat rectangle over the plate wall; seat 4 did not inspect it), TV1 no, TV2 yes, TV6 no.

**Decision.** TJX, 2026-12-08, on AmgOneF1: a dash whose panel leaves hardware or material findings reported but not fixed is held for new plates ("New hardware images we want best of the best"). This dash is held for fix round 4, followed by a new closing review and a new panel. It is not merged with these findings open.

Finding · seats · checker · what is done (round 4 unless marked [R], report only):
1. The band does not separate from the chrome lip; ranks 3 and 4 invert; the band head is 2.3–2.9:1 against its channel · 1, 2, 4 · confirmed · board first: the band in a saturated palette role, ≥ 3:1 against the channel, added light over the opal instead of an opaque arc.
2. The whole ring carries the limiter · 1 · confirmed in part (the brief asks for the ring, the family asks for a glow at the redline end) · the decision is recorded in RESEARCH §6.
3. The shift stage is dimmer than the green stage · 2 · confirmed · lift the 0.75 gradient stop.
4. The lit-lamp catchlight is a flat, fixed dot · 1, 4 · confirmed · a radial gradient that turns with the key light.
5. The metal shows constant-width hooks and flat lobes · 1, 4 · confirmed · a narrower, dimmer ring light in the twelve-fold band; the falloff is a kit request.
6. The channel and diffuser are an even grey; the spun parts show no cross-grain streak · 4 · confirmed · re-render the plate with a dim softbox or HDRI on the local card.
7. The redline overlaps the plate wall · 1 · confirmed · move it outside the wall, or print it into the plate.
8. The squares band never shows; the response label is never rendered · 1, 3 · confirmed · no flip from neutral; one review frame with the cylinder setting.
9. The twelve-fold state is a near-centred rosette · 1, 3 · confirmed · a larger pattern shift, or a recorded reason.
10. The boards lag the code (V16) · 1 · confirmed · update the four boards and export them again.
11. V15 no · 1 · not confirmed.
12. TV2 no · 1 · not confirmed.
13. The Exo 2 comment is stale · 1 · confirmed · fix the comments.
14. Plain-type gear and speed, the shared skeleton (TV6) · 1, 2, 3, 6 · confirmed · board first: gear and speed as instruments of the dish, not plain type beside it.
15. The Penpot page ID and board IDs are missing from the handover · 1 · confirmed · add both.
16. Cited evidence is missing or from older builds · 1, 3, 4, 5 · confirmed · capture it again into `review/close/` and correct the paths.
17. The render head is stale · 2, 5, 6 · confirmed · log the head beside the closing render.
18. The live bench is from v11 · 5, 6 · confirmed · run both benches again on the final head.
19. OOP9: no parked or dimmed GPU number · all · confirmed · [R] tool request (`preview-export` has no parked state).
20. Goldens: no adapter line, not checked again after `34cdbe64` · 6 · confirmed · lavapipe check twice on the final head, with the adapter line quoted.
21. The panel gate passes on the direction-check heading · 5, 6 · confirmed · heading renamed (`### Direction-check panel`); shared-test request.
22. V12 is answered against the page's own badge · 1, 2 · confirmed · fixed with item 1 plus `figure_zone`, or answered no.
23. The 03 glance zones are misplaced · 2 · confirmed · move the boxes, correct the numbers.
24. The right group sits near the scrim feather · 2 · confirmed in part · settle it with `--fit`.
25. A hood pick shrinks the cockpit layout · 2 · confirmed in part · [R] shared OSD request.
26. `num_cylinders` is unverified; the matrix note and the dash count · 5, 6 · confirmed · note it in the matrix and README.
27. The line 7 wording · 5 · confirmed · rewrite the line.
28. The band and the lamps use different shift thresholds · 5 · confirmed in part · `at_shift` from the raw `shift_fraction`.
29. A `StrobeClock` duplicate; `HZ_BAND` · 5 · confirmed / in part · use `StrobeClock`, and write the reason for the Hz band.
30. A `box_filter` duplicate; no reason for `smoked_lens`; KPR7 (four unused prebuild files) · 4 · confirmed / in part / confirmed · call `img::box_down`, add one line of reason, list the unused files.
31. The ledger points at the stale Drive master · 4 · confirmed · name the D: master, and mark the Drive copy superseded.
32. `make_texture` leaves a seam cross · 4 · confirmed · [R] coordinator request.
33. TASK.md is stale; the "p50" wording · 4, 6 · confirmed · update both.
34. The claimed `update` tests, "parse once", and the `limiter_drift` test · 5, 6 · confirmed · add the tests.
35. R7, R9, R11, R13, R14 (OSD row wording, `animating()` and the key spring, research rows not built, duplicated constants, tests that restate constants) · 5 · confirmed · as the seat proposed.
36. σ 0.534 is not from a cited source (DGM10) · 3, 5 · confirmed · name it a design value in RESEARCH §6, or use 0.535.
37. Research F1, F5, F7 and F8; F2 in part · 3 · confirmed · correct the lines.
38. ComfyUI was absent at the last asset pass; no ComfyUI asset ships (lines 30, 32) · 4 · confirmed · round 4 retries a seamless opal texture on the local card; else [R].
39. The direction check ran after fix rounds (line 35) · 6 · confirmed · [R].
40. The five goldens and the KPR walk came late (line 41, AHP1) · 1, 3, 4, 5, 6 · confirmed · [R]; AHP1 now reads no.
41. The cold reviewer answered "don't know" (V13, AHP2) · 1, 3 · confirmed · [R].
42. Cloud spend; watchdog stops (line 34) · 6 · confirmed · line 34 corrected: $1.379 over four runs, two stopped by the pod's watchdog.
43. V6 and V25 are answered yes with a no inside (line 39) · 6 · confirmed · answer them no and report them.
44. The strobe starts at f27, which is not logged · 6 · confirmed · log it; run `flash` over 27–41.
45. The idle dish is a black disc · 4 · confirmed, the recorded decision F22 · no change.
46. QA F10: the v11 numbers against `render_head` · 6 · not confirmed (different builds).

## Fix round 4 (v14 to v14e): every confirmed finding of the first closing panel
Commits: `2179218a` v14 (board v14.1 first: gear in the still zone, crown lamps, pods; code, recipe and docs), `d14ca8b1` anti-glare pod windows and the smoked tint under the digits, `2d6a5969` v14 goldens, `053cbee1` the ComfyUI etched grain in the opal diffuser, `9f37516b` v14e goldens. Final render `053cbee1` (`mockups/FaradayMandala/review/render_head.txt`), on the RTX 3070 Ti under gpu-lock; evidence in `D:\FH6\dashes\faraday_mandala\review\close_v14e\`. Penpot: page `65dba100-933b-8017-8009-03d1c9ad1b9b`, boards v14.1 `542f67cd-31f9-803a-8009-1152e842be58` (01), `…1152e8d523a9` (02), `…1152e99e054b` (03), `…1152ea4a0eda` (04), notes `93a2be9b-27c0-8018-8009-04d3f6ea2490`; exports `D:\FH6\dashes\faraday_mandala\boards\v14_*.png`.

Item · status · commit and evidence ([R] = report only: not a hardware, asset, recreation or TV6 finding, or history that cannot be redone):
1. Band against the lip, ranks 3 and 4 · fixed · `2179218a`: the band in the palette's primary at 0.32, added light over the opal, on the lamps' shift frame; contrast measured in the closing review below (V6).
2. The whole ring carries the limiter · fixed (decision) · `2179218a`: RESEARCH §6 item 13.
3. Shift stage dimmer than green · fixed · `2179218a`: the 0.75 stop lifted.
4. Flat fixed catchlight · fixed · `2179218a`: a radial gradient that turns with the virtual light.
5. Constant-width hooks, flat lobes · fixed · `2179218a`: the twelve-fold ring light narrower and dimmer; a falloff curve in the kit stays a request (Requests for shared code), not needed for the fix.
6. Even grey channel and diffuser, no cross-grain · fixed · `2179218a` (low softbox across the grain, studio HDRI at 0.03) and `053cbee1` (the etched grain in the opal; `close_v14e/etch_ring_prev.png` against `etch_ring_new2.png`).
7. Redline over the plate wall · fixed · `2179218a`: outside the ticks, round ends.
8. Squares band never shows; response label never rendered · fixed · `2179218a`: no flip out of neutral (`a_change_out_of_neutral_does_not_flip`); the label reads "RPM" and adds Hz and cylinders when the count is known (RESEARCH §6 item 17).
9. Twelve-fold a near-centred rosette · fixed · `2179218a`: the still zone holds the gear, and the twelve-fold fills the dish as a ring of cells round it (`mockups/FaradayMandala/03_redline_strobe_crop.png`).
10. Boards lag the code · fixed · `2179218a`: boards v14.1, exported.
11, 12, 46. Not confirmed by the checker.
13. Stale Exo 2 comment · fixed · `2179218a`.
14. Plain-type gear and speed, shared skeleton (TV6) · fixed · `2179218a`: board v14.1 first; the gear in the still zone, the rpm and speed in pods joined by necks, the lamps on a crown.
15. Penpot IDs missing · fixed · this section and README.
16. Cited evidence missing or old · fixed · `close_v14e` (glance, static, stretch, flash 27–41 and 30–41, motion, cvd, live bench, etch sheets).
17. Render head stale · fixed · `render_head.txt` = `053cbee1`.
18. Live bench from v11 · fixed · run again at `2d6a5969` (Live bench below; the cluster code is the same at `053cbee1`, which changed only the plate's pixels).
19. OOP9, no parked GPU number · [R] tool request: `preview-export` has no parked state.
20. Goldens: adapter line, checked again · fixed · `9f37516b`: "image goldens: Check on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))", twice with no `.actual.png`, rewritten byte-identical, WSL as root.
21. The gate passes on the direction-check heading · fixed here (`### Direction-check panel`; the first closing panel renamed) · the shared-test request stays [R].
22. V12 against the page badge · answered in the closing review below.
23. 03 glance zones misplaced · fixed: zones on the v14 layout (gear −60,−70,120,140; rpm −570,−38,210,56; speed 400,−42,180,72), `close_v14e/glance_v14e`.
24. Right group near the scrim feather · measured, reported: on the cockpit composite the right pod ends at 4K x 2614, inside the scrim feather (the car's centre screen shows past x ≈ 2600, `close_v14e/right_pod_scrim.png`); the pod is opaque and the speed reads 7.2–7.6:1 there (`glance_v14e`). `preview-export --fit` renders a fixed sample cluster, so it cannot settle this for a dash; the scrim's shape is the shared fit model. The dash stays inside the envelope (x ±694 of ±720). An HMI fit finding, not hardware: left to the panel.
25. A hood pick shrinks the cockpit layout · [R] shared OSD request.
26. `num_cylinders` unverified · fixed · `2179218a`: the matrix row and README say so.
27. Line 7 wording · fixed · `2179218a`.
28. Different shift thresholds · fixed · `2179218a`: `at_shift` from the raw `shift_fraction`.
29. `StrobeClock` duplicate, `HZ_BAND` · fixed · `2179218a`: the kit's `StrobeClock`; the reason written.
30. `box_filter` duplicate; `smoked_lens` reason; KPR7 · fixed · `2179218a` (`img::box_down`, the lens's reason) and `053cbee1` (the lens's doc comment no longer split by the window's); KPR7 listed under Requests for shared code.
31. Ledger points at the stale Drive master · fixed · `2179218a`: the D: master named, the Drive copy marked superseded.
32. `make_texture` leaves a seam cross · fixed for this dash · `053cbee1`: the ring is mapped into one quadrant of the tile, clear of the cross and the edge blend (test `the_opal_grain_comes_from_comfyui_clear_of_the_seam_cross`); the shared seam pass stays a coordinator request.
33. TASK.md stale; "p50" wording · fixed · `2179218a`, and TASK.md again with this section.
34. Claimed tests missing · fixed · `2179218a`: `update` tests, fonts parsed once, `limiter_drift_keeps_mean_slope`.
35. R7, R9, R11, R13, R14 · fixed · `2179218a`.
36. σ 0.534 not cited · fixed · `2179218a`: a design value (RESEARCH §6 item 14).
37. Research F1, F5, F7, F8, F2 · fixed · `2179218a`.
38. No ComfyUI asset ships · fixed · `053cbee1`: `OPAL_ETCH` (SDXL, seed 73307, 4096 px, neutral over a 40 px window) in the diffuser; at 1:1 the unlit ring shows a fine etched mottle (`close_v14e/etch_ring_new2_1x.png`); the static p95 of the plate is unchanged (0.071). The upscaler's fine hatching shows only at 4x.
39. Direction check after fix rounds · [R] history.
40. Five goldens and KPR walk late (AHP1) · [R] history; AHP1 stays no.
41. Cold reviewer "don't know" (V13, AHP2) · [R] history.
42. Cloud spend, watchdog stops · fixed · `2179218a`: $1.379 over four runs, two stopped by the pod's watchdog.
43. V6 and V25 yes with a no inside · answered in the closing review below.
44. Strobe starts at f27 · fixed: the shift lamps' strobe starts on frame 27 (8492 rpm, 98%); `flash --frames 27-41` (`close_v14e/flash_27_41.png`): only the 11 lamps flash, 10 Hz at 3 on / 3 off, worst 10° field 3111 of 21526 px², tallest 26 px (strip 42): yes; no digit flashes.
45. Idle dish a black disc · recorded decision F22, no change.

Two more measured on the final render: the left window's reflection where the rpm digits end (coordinator, 2026-12-08) was a hard streak at v14 (rpm 4.3–4.6:1); after `d14ca8b1` the rpm is 5.7–6.3:1 and the speed 7.2–7.6:1 in all four states (`close_v14e/glance_v14e`). The motion spike at frame 10 is the data's own step (N, 900 rpm, to 3rd, 2600 rpm).

## Second closing review (v14f; held for fix round 5)
Final build v14f, code and head `0292dcf0` (`review/render_head.txt`), rendered on the RTX 3070 Ti under gpu-lock, 2026-12-08. Evidence: `D:\FH6\dashes\faraday_mandala\review\close_v14e` (`*_v14f` files are the final build; `blind_9137/` is the cold reviewer's packet, its key `blind_key_9137.txt`).

### Cold reviewer (once, packet `mockups/blind/9137/`, logo zone 280,154,320,56 masked)
Noticed first the gear "4", then the patterned dish and its arc, then the rpm and speed pods. Display: "don't know". Glance read of 8 frames: the gear right on all 8, the speed within 1 on all 8, the rpm zone right on all 8, and the shift lights as each frame shows them (lit on the strobe's on frames, dark on its off frames). References R1 to R3 (the Kudrolli and Gollub plates): layout different both ways round; only the hexagonal cells in a round dish alike. Its findings, and what was done:
- Unlit lamps read as slotted screw heads, not lamps · fixed in `0292dcf0`: the lens's mirror coat drew the overhead strip as a thin bar; the coat is now 0.16 rough and the lens reads as a smoked dome with a soft glint (`lamps_unlit_v14f_x3.png`).
- The "7" crowded on the right neck, grey on grey · fixed in `0292dcf0`: a smoked inlay under a numeral that lands on a neck (`neck_seven_v14f_x2.png`; test `a_numeral_on_a_neck_gets_a_smoked_inlay_and_one_on_the_black_does_not`).
- Cells drawn as partial arcs; loose fragments round the gear · not fixed: the glints are the key light's catchlights on wave flanks tilted towards it (mod.rs, the glint comment), and the fragments are the cells the still zone cuts; a physical read, recorded.
- Pods read as generic grey UI panels · not fixed: they are the plate's brushed gunmetal pods with smoked windows (board v14.1); reported for the panel.
- Labels and scale numerals small and grey; thin digits · not fixed: static ink is held under the 20% burn-in cap; the readouts measure 5.7–7.6:1 and their caps are over 17.7 px (V8).
- The limiter swirl behind the gear · not fixed: the gear reads 17.8:1 over it (glance 03).
- Lamps fill from both ends inward · not fixed: the crown fills symmetrically towards the top lamp (board v14.1).
- The idle dish is empty black · recorded decision F22.

### Measurements (visual-review, CPU)
Glance, cockpit composite, all four states (`glance_v14f`): gear 13.9 / 17.2 / 17.8 / 17.0:1 (needs 7), speed 7.2 / 7.6 / 7.4 / 7.3:1, rpm 6.3 / 6.1 / 5.7 / 6.1:1 (need 4.5): yes. Static over the four states and the sequence: p95 at most 0.2, dimmer than the live data: yes. Stretch: 0 px not off outside the envelope plus 40 px. Flash 27–41 (`flash_27_41_v14f.png`): the 11 lamps at 10 Hz, 3 on / 3 off; worst 10° field 3096 of 21526 px²; tallest 26 px (strip 42): yes; a 72 px area at 1 on / 6 off is the band head's step onto the limiter. Motion: idle settles (frames 6–9 still), no stall, one spike at frame 10, the data's own step from idle to the pull. CVD: every state reads by brightness, position or count. GPU (preview-export): 0.209 / 0.242 / 0.252 / 0.328 ms, sequence p99 0.253.

### Checklist (V1–V26)
- V1 no: the closing expectations were frozen on 2026-12-08 for v13; the v14 layout was built from board v14.1 and they were not frozen again before its renders were opened. Reported.
- V2 no: no new cold description was written by the builder for v14f; the cold reviewer's first look above stands in. Reported.
- V3 yes: one fresh reviewer, once; each finding fixed or not fixed above.
- V4 yes: the gear first.
- V5 yes: gear, speed, rpm zone and lamps right on all 8 frames.
- V6 yes for gear, speed and rpm in all four states; the band head and the lit lamps are not boxed by `glance` here: NOT ASSESSED for them, left to the panel (items 1 and 43 of the first panel).
- V7 yes: the squint views of 02 and 03 differ plainly (blue ring against the red-orange ring and lit crown, `squint_v14f.png`), and the strobe's on and off frames differ (flash map).
- V8 yes: gear cap 116 (≥ 40), rpm and speed caps over 17.7 px (Geom), strokes over 1 px.
- V9 yes: no digit flashes on the limiter.
- V10 yes: in the squint view the labels fade first and the gear last.
- V11 yes (static).
- V12 yes: the band takes the palette's primary, red only on the limiter; every CVD panel reads.
- V13 no: "don't know" (a concept dash; AHP2). Reported, not asked again.
- V14 yes: the feature inventory is the v14.1 board's, measured on the render (`HANDOVER`, Fix round 4, item 14).
- V15 yes: blurred, the board v14.1 and the render show the same masses (dish, crown, two pods).
- V16 yes: board v14.1 against the render, zones in place; the v14f changes (lens coat, inlay) are noted on the Penpot notes board (`75ca64ea…` for v14e; v14f's two fixes are material and a numeral inlay, no zone moved).
- V17 yes: chrome lip, brushed gunmetal crown and pods, smoked PMMA lenses, etched opal, smoked windows; one key light.
- V18 yes: the materials checks that apply (metal, PMMA, opal, cover glass); glass optics do not apply.
- V19 NOT ASSESSED: no optical glass on this dash.
- V20 yes (stretch).
- V21 yes: discrete signals change on the data's frame; no stall.
- V22 yes (flash 27–41 and 30–41).
- V23 yes: `gear_40_50` of the first closing review holds; the gear sits in the still zone and changes on frame 42 with no blank or doubled frame (sequence frames 42–44).
- V24 yes: motion profile, every change is driven by the data.
- V25 yes: the before render (`mockups/_before/FaradayMandala/`) against v14f differs where the fix rounds changed it.
- V26 yes: goldens on WSL lavapipe, checked twice, byte-identical (`0292dcf0`).

### What the review set could not show
The parked or dimmed GPU time (item 19); the response label with a known cylinder count (no review state sets one; unit-tested); the hood view (cockpit-only dash).

## Second closing panel (v14f; held for fix round 5)
Six-lead review panel on the final build v14f (code `0292dcf0`, renders at `61af2f3a`, code-identical), 2026-12-09. The six seats ran in parallel, then the checker (Project Lead, 2026-12-09). Full reports: `D:/FH6/dashes/faraday_mandala/review/close_v14f/panel/` (`seat1_design_director.md` … `seat6_qa_release.md`, `checker.md`).

Reviewers: the design director (`hmi-design-director`, hat 3C), the HMI/UX lead (`hmi-ux-lead`), the research scout (`research-scout-lead`), the technical artist (`tech-artist-lead`), the Rust systems lead (`rust-systems-lead`), the QA lead (`qa-release-lead`); the checker (`review-panel-checker`).

Their no answers, in short:
- design director: lines 22, 26, 27, 42, 43; V10, V15, V18; AHP1, AHP2, AHP4, AHP12; OOP3; TV1, TV6.
- HMI/UX lead: lines 22, 43, 44; V6, V10, V11, V12; OOP5; DGM1, DGM2; TV1, TV6.
- research scout: lines 42, 44; V13, V14, V15; AHP1, AHP2.
- technical artist: lines 27, 30, 32, 33, 41, 43; V17, V18; KPR4, KPR5, KPR7, KPR8; AHP12; OOP3; TV1, TV6.
- Rust systems lead: lines 6, 13, 41, 43; KPR5, KPR6, KPR7; OOP9, OOP11.
- QA lead: lines 5, 6, 13, 35, 37, 39–44; V25; OOP9; DGM13, DGM14. Workspace clippy is clean; `cargo test -p fh6-clusters --test dash_gates` fails on this head (G2/G3, the matrix row's note; seats 5 and 6 and the checker, each its own run).

### Findings (finding · raised by · checker), and what was done
Nothing was fixed after the panel: the Project Lead's STOP of 2026-12-09 (TJX: "i just wanted a simple comfy ui test and blender test. then penpot setup nice for now then everything stop.") came while the checker ran. Every finding below is **not fixed, held**, and the dash does **not** merge.

1. Speed, rpm and band sit at one level in the squint view; the rpm pod copies the speed pod · design director · confirmed in part (the dish level depends on the zone)
2. Pods are boxed panels with plain type; the hardware reads as one plate (TV6) · design director, HMI/UX, research scout, technical artist, Rust systems · confirmed
3. The ComfyUI etch is not visible at glance (lines 27, 32) · design director, technical artist · confirmed
4. Pod windows are a flat #161616 box · design director, technical artist · confirmed
5. The square band shows clipped white LED-matrix glints · design director · confirmed
6. The contours are constant-width line art · design director · confirmed
7. Identical hooks; V15 masses differ from the reference · design director, research scout · confirmed
8. AHP12: zone arc across the neck and the "7" inlay, ticks on the necks, inlay reads as a decal · design director, technical artist · confirmed
9. Necks meet the lip with no contact line · design director · confirmed
10. The pod bezel catch line clips at 1.0 and is static at rest · design director, HMI/UX, technical artist · confirmed in part (it moves under lateral G)
11. Lamp hue steps back towards orange at the shift point · design director · confirmed
12. Twelve-fold not recognisable in 04 · design director, research scout · confirmed in part (03's disorder is expected)
13. `figure_zone` not implemented; V12 badge · design director, HMI/UX, Rust systems · confirmed (whether V12 fails once declared is unsettled)
14. Right pod reaches the car's centre screen · design director, HMI/UX · confirmed
15. Boards lag the code (no zone arc or inlay, Hz label, serif fallback) · design director, research scout · confirmed
16. AHP1 and line 41 late; line 30; line 35 · design director, research scout, technical artist, Rust systems, QA · confirmed (history)
17. AHP2 and V13: cold reviewer "don't know" · design director, research scout · confirmed (history)
18. OOP9: no parked GPU number · design director, HMI/UX, Rust systems, QA · confirmed
19. At the limiter the band leads the lamps · HMI/UX · confirmed
20. The shift stage is the dimmest lamp state; L5 2.9:1 · HMI/UX · confirmed
21. The static units digit "0" · HMI/UX · confirmed
22. "MPH" and "RPM" labels at 2.1:1 at the blur gate · HMI/UX · confirmed
23. Crown lamps over the numerals 3 to 6 · HMI/UX · confirmed (geometry; the misread is a judgement)
24. Blind read answers not stored; the packet is v14e · HMI/UX · confirmed
25. Flash areas inside the metal not named in the handover · HMI/UX, Rust systems, QA · confirmed
26. A hood pick draws the cockpit layout at 0.68 · HMI/UX · confirmed (already a shared request)
27. Closing review on v14f walks only V1–V26 (lines 1–44 and the KPR, AHP, OOP and DGM answers are v13's; line 39) · research scout, technical artist, Rust systems, QA · confirmed
28. V14 has no measured inventory; V15 answered with the board · research scout · confirmed
29. Handover shots and the before/after pair are v13's · research scout, technical artist, QA · confirmed
30. RESEARCH: stale §11.1 bullets, SOURCES.md, B2/L1 citations, D3 citation, crown named as B1, sibling check, solver, §12 · research scout, Rust systems, QA · confirmed
31. B4 citation misattributed · research scout · not confirmed (Edwards & Fauve abstract cited; superlattices unsettled)
32. D4 correction claim is an inference; two sources returned 403 · research scout · not re-checked (no web access)
33. Limiter state may read as a rosette · research scout · not confirmed
34. Cylinder premise missing from the coordinator request · research scout · confirmed
35. Render-head files disagree · research scout, Rust systems, QA · confirmed
36. Masters list and ASSETS row stale; recipe doc comment contradicts itself · technical artist · confirmed
37. Unlit lens glint is a streak, not a key-side point (E1) · technical artist · confirmed in part ("two light directions" not confirmed)
38. Necks an even grey (M1); no cross-grain streak on the spun channel (M3) · technical artist · confirmed (M3 on the rest plate only)
39. KPR4: hand-rolled bpy material and a private render · technical artist · confirmed
40. KPR5: undocumented opal builder; `hero/texture.rs` and `bosch_ddu.rs` touched but "None" recorded · technical artist, Rust systems, QA · confirmed
41. KPR7: four prebuild files unused · technical artist, Rust systems · confirmed
42. KPR8: the etch has hatch and swirl defects where the ring samples · technical artist · confirmed (the Rust systems seat's KPR8 yes not confirmed)
43. Lit lamps are vector discs; the band core is a hard stripe · technical artist · confirmed
44. `dash_gates` is red (matrix row note) · Rust systems, QA · confirmed
45. Live bench and line 13 output not from the final build · Rust systems, QA · confirmed
46. OOP11: the numeral inlay paints over clear pixels · Rust systems · confirmed (design director's and technical artist's OOP11 yes not confirmed)
47. Hz readout loses its leading digit at 1000 Hz or more · Rust systems · confirmed
48. `NECK` missing from the recipe-sync test · Rust systems · confirmed
49. A reverted font leaves the role face · Rust systems · confirmed
50. Setting looked up every frame; band constants restated; minor scope and forwarder · Rust systems · confirmed
51. Gate scripts hide failures (piped into grep) · QA · confirmed
52. Golden re-check on the head interrupted (DGM13, V26) · QA · confirmed
53. OSD close can replay a gear change (DGM14) · QA · confirmed in part (on-screen effect unsettled)
54. TASK.md and HISTORY.md stale · QA · confirmed
55. HANDOVER:96 items (5) and (9) and the `SHIFT_BAND` doc describe behaviour v14f lacks · checker (from HMI/UX and Rust systems evidence) · confirmed

### Confirmed findings that hold the merge (TJX, 2026-12-08: hardware, asset, material, recreation or 2027-look)
These are the findings that hold the merge under TJX's 2026-12-08 rule:
- 2: pods as boxed panels with plain type; the hardware as one plate (**hardware, TV6**)
- 3: the ComfyUI etch is not visible (**asset**)
- 4: pod windows a flat #161616 box (**material**)
- 5: clipped white square glints (**material**)
- 6: contours as constant-width line art (**material/recreation**)
- 7: identical hooks; V15 masses differ (**recreation**)
- 8: AHP12 neck joinery: zone arc, ticks, inlay decal (**hardware**)
- 9: no contact line between neck and lip (**hardware**)
- 10: static bezel catch line at 1.0 (**material**)
- 12: twelve-fold not recognisable in 04 (**recreation**)
- 14: right pod at the car's screen (fit; its fix is a plate change, **hardware**)
- 17: AHP2 "don't know" (**recreation**, history)
- 37: unlit lens glint, E1 (**material**)
- 38: necks M1 and channel M3 (**material**)
- 42: KPR8 etch defects (**asset**)
- 43: lit lamps as vector discs; band core stripe (**material**)

Also holding: `dash_gates` red (finding 44: move the note out of the inputs cell of `docs/TELEMETRY_USAGE_MATRIX.md:201`), and TJX's rev-limiter rule of 2026-12-09 (RL1 to RL22, `AGENTS.md` of this folder): the 11-lamp crown is a lamp row the benchmark does not have (its ring of lamps is the band), so the crown likely has to go into the dish's own form. Not yet answered line by line.

## Fix round 5 (v15): every confirmed finding of the v14f panel
Project Lead's RESUME (2026-12-09): fix the confirmed findings, the visible ones board first. The plan went onto the notes board first (`FaradayMandala · notes`, text "v15 plan", 2026-12-09). The v15 render of the four states went onto the same board afterwards ("v15 render, four states") with a note, so the board and the code now agree. Renders: `mockups/FaradayMandala/` and `D:\FH6\dashes\faraday_mandala\renders\2026-12-09_v15\`; review images in `mockups/FaradayMandala/review/v15/`.

Numbers are those of the v14f panel's list (`## Second closing panel (v14f)` below).

| # | Finding | What was done |
|---|---|---|
| 1 | Speed, rpm and band at one level; the rpm pod copies the speed pod | Fixed. The rpm cap drops from 56 to 44, under the speed's 70 (rank 3 under rank 2). The speed is Exo 2 400 instead of 300. From the shift point the band dims to 0.4. |
| 2 | Pods are boxed panels with plain type; the hardware reads as one plate | Fixed in part. The pods are narrower (x ±644), with rounded ends (R 64) and windows R 36. The neck joints separate the parts. The type is heavier (speed Exo 2 400, labels 600). The plate is still one hardware family by design (RESEARCH §6 item 15). |
| 3 | The ComfyUI etch is not visible at glance | Fixed in part. Its colour and roughness spread rise (0.35 to 0.6 and 0.15 to 0.25), but see 42. |
| 4 | Pod windows are a flat #161616 box | Fixed. `WINDOW_SMOKE` 0.95: near-black glass. |
| 5 | The square band shows clipped white LED-matrix glints | Fixed. `SQUARE_KEY_CUT` 0.75 steps the key down while the squares lead. The denser lattice (7) makes each glint smaller still. |
| 6 | The contours are constant-width line art | Reported, not fixed: the contour width comes from the kit's `RingLight` box filter, a shared kit change (request 2). The Project Lead was told on 2026-12-09. |
| 7 | Identical hooks; V15 masses differ from the reference | Fixed. The brief's 36 px cap was its "at most 21 cells across" over a Ø760 dish. Over the Ø406 metal it gave 11 cells, an annulus of large hooks. `CAP_PX` is now 22: 18.5 cells at max rpm and 12.9 at cruise, a lattice filled to the rim (`02_mid_cruise_crop.png`). |
| 8 | Zone arc and ticks across the necks; the inlay reads as a decal | Fixed. The ticks and zone arcs leave a gap at each neck (`on_neck`, `clear_of_necks`, tested). The inlay is clipped to the neck (tested). `review/v15/neck_right_x3.png` |
| 9 | Necks meet the lip with no contact line | Fixed. A 3 px matte near-black joint where each neck meets the channel wall (`fm_neck_joint`). |
| 10 | Pod bezel catch line clips and is static | Fixed. The bezel is polished gunmetal at roughness 0.2 instead of mirror chrome (chrome at 0.2 stood as an even 0.30 ring in every state). `static`: structure at or under 0.2 (p95): yes. |
| 11 | Lamp hue steps back towards orange at the shift point | Fixed. From the shift point every lamp takes the steady `shift` colour. There is no per-lamp stage hue at the shift. |
| 12 | Twelve-fold not recognisable in 04 | Fixed in part. The denser lattice shows the twelve-fold's rings of spots in 04. No reference photograph of a twelve-fold pattern exists (RESEARCH, reference pages), so this read stays unbenchmarked. |
| 13 | `figure_zone` not implemented | Fixed. The metal disc, scaled for the hood (tested). |
| 14 | Right pod reaches the car's centre screen | Fixed. The pods end 50 px further in (x ±644, 4K x 2564). |
| 15 | Boards lag the code | Fixed. The v15 render and a note are on the board. |
| 16, 17 | History: late goldens and KPR walk; the cold reviewer said "don't know" | History: they stand as recorded. The cold reviewer runs again at the v15 closing review. |
| 18 | OOP9: no parked GPU number | Answered from the live bench (parked and dimmed frames, `## Live bench`). `preview-export` has no parked state (request 7). |
| 19 | At the limiter the band leads the lamps | Fixed. The band dims to 0.4 of its level from the shift point (`SHIFT_BAND` now applies to the drawn band). |
| 20 | The shift stage is the dimmest lamp state | Fixed, in two steps. First, the shift lamps' core was lifted to 0.7 luminance. The closing review still measured the last green brighter at a glance (0.395 against 0.329), because a green light has three times a red one's luminance. So the build-up lamps are now held under 0.2 luminance with their hue kept (`hold_under`): 0.242 against the shift's 0.329 (RL11; test `the_shift_lamps_are_the_brightest_the_ring_shows`). |
| 21 | Static units digit "0" | Fixed. The rpm moves in 10 rpm steps (the backlash still holds it through the limiter bounce). |
| 22 | "MPH" and "RPM" at 2.1:1 in the blur gate | Reported. The legends are static, so they stay under the 0.20 static cap, which no thin legend can reach 4.5:1 under (as on `main` for AmgMbuxSupersport and BoschDdu; request 1). They are larger now (unit cap 28, label cap 22, Exo 2 600). |
| 23 | Crown lamps over the numerals 3 to 6 | Deliberate: the crown carries the lamp ring outside the scale. The numerals stay inside the crown's track (tested). |
| 24 | Blind read answers not stored; the packet is v14e | A new blind packet is made at the v15 closing review, and its answers are stored. |
| 25 | Flash areas inside the metal not named | Fixed. On the limiter only the 11 lamps flash (`flash --frames 30-41`: 11 lamp areas, 3 on / 3 off, 27 px tall). The metal's drift stays smooth. At the shift point the ring is steady; it strobes only on the limiter. |
| 26 | Hood pick draws the cockpit layout at 0.68 | Shared request, as before (catalog row: cockpit only). |
| 27–30, 34–36 | Stale closing review, inventory, handover shots, RESEARCH, coordinator request, render-head files, masters list | Fixed. The v15 closing review is written from scratch on the final head. RESEARCH was corrected: B2 verified, the crown named, the cell count, the colour, the solver, §12, the D3 citation, and the sibling check extended by eight dashes. SOURCES.md was corrected and copied beside the mockups. The masters and assets were rewritten below. |
| 31–33 | B4 citation; D4 inference; limiter rosette | The checker did not confirm these, or did not re-check them; no change. |
| 37 | Unlit lens glint is a streak | Fixed. The lens coat roughness is 0.35 instead of 0.16: a soft dome glint (`review/v15/lamps_x3.png`). |
| 38 | Necks an even grey; no cross-grain streak | Fixed for the necks: the brushed finish at roughness 0.2 with full grain reads as streaks. The spun channel's cross-grain streak (M3) is not fixed; it lies under the lit band. |
| 39 | KPR4: hand-rolled bpy material and a private render | Reported: the hero cookbook has no textured-dielectric builder. The opal builder is spliced in once (tested). Moving it into `hero::mat` is shared code. |
| 40 | KPR5: shared files touched without a record | Fixed in the record: see `## Shared places touched`. |
| 41 | KPR7: four prebuild files unused | Shared request 4, as before. Those files are on `main`. |
| 42 | KPR8: the etch has hatch and swirl defects | **Reported, in a fix loop.** Seeds 73307, 73419 and 73421, and one prompt change, all show cross-hatch and fold striations at 1:1 where the ring samples the neutral master. The raw 1024 px SDXL output is a clean grain (`review/v15/etch_raw_1024.png`), so the defect comes in with the shared upscale and normalisation (4x-UltraSharp, then the 0.08 spread over a 40 px window). Seed 73419, the least-bad one, ships. Told to orch-abstract on 2026-12-09 (request 8). |
| 43 | Lit lamps are vector discs; the band core is a hard stripe | Fixed. A lit lamp is light added inside the rendered lens: an emission core falling off through the dome and spilling onto the crown (RL3), so the lens's own glint and rim show. The band's light has a radial profile across its width, with no stripe. |
| 44 | `dash_gates` red (matrix row note) | Fixed. The note is out of the inputs cell, in the paragraph above the table. |
| 45 | Live bench not from the final build | Re-run at the final head (`## Live bench`). |
| 46 | OOP11: the inlay paints over clear pixels | Fixed. It is clipped to the neck (tested). |
| 47 | Hz readout loses its leading digit at 1000 Hz | Fixed. Four cells from 1000 Hz. |
| 48 | `NECK` missing from the recipe-sync test | Fixed. The recipe's `NECK` is public and checked. |
| 49 | A reverted font leaves the role face | Fixed. The faces `new()` chose are kept and restored. |
| 50 | Setting looked up every frame; band constants restated; minor | Fixed. The setting is read on a resume and once every 60 frames. `band_r` and `band_w` derive from `hardware::BAND`. The empty scope now sets the additive blend, and the forwarder has logic. |
| 51 | Gate scripts hide failures | Fixed. The scripts use `set -o pipefail`, check `PIPESTATUS`, and quote the `test result:` lines. |
| 52 | Golden re-check interrupted | Fixed. Goldens written and checked twice on the final head (`## Closing review`). |
| 53 | OSD close can replay a gear change | Reported. While the OSD is open the host updates the dash with dyno data at a normal `dt`, so the resume guard does not fire. Telling an OSD close apart needs a host signal (request 9). |
| 54 | TASK.md and HISTORY.md stale | Fixed with this round. |
| 55 | HANDOVER describes behaviour v14f lacks | Fixed. The band and the key now step down from the shift point, and the setting is cached, as the text says. |

Rev limiter (TJX's golden rule and RL1–RL22): the rev indication is the dash's own lamp ring. The 11 crown lamps are the B1 ring of lamps, and the metal mirrors the lit band. Build-up fills outside-in on the palette stages. At the shift point all 11 lamps hold the steady shift colour (no strobe), the band turns the shift colour and dims, and the key steps down. On the limiter (the shared `Signals::on_limiter` latch: in at 0.985 × the limiter rpm, out below 0.975) the ring strobes at 10 Hz from a lit first frame, under 42 px tall; it breathes at 2 Hz under reduced flash, and the lattice drifts into chaos. Only the limiter strobes (tested: `the_ring_is_steady_at_the_shift_point_and_strobes_only_on_the_limiter`). The dash reads the shared `Signals::on_limiter` since the merge of `main` (`def56088`) and has no limiter constants of its own (RL8).

## Third closing review (v15, `4398c3a5`; held for fix round 6)
Final build v15 at `4398c3a5` (merged with `main` at `def56088`), rendered on the RTX 3070 Ti under gpu-lock on 2026-12-09 (`mockups/FaradayMandala/review/render_head.txt`). The render came from the working tree that became `4398c3a5`, the same code. Evidence is in `mockups/FaradayMandala/review/close15/` and `D:\FH6\dashes\faraday_mandala\renders\2026-12-09_v15\`. The blind packet is `mockups/blind/9415/`; its key is `D:\FH6\dashes\faraday_mandala\review\blind_key_9415.txt`.

After fix round 5, two changes came in this review:
- the merge of `main` gave the shared `Signals::on_limiter` latch, which the dash now reads in place of its own (RL8);
- the shift lamps measured dimmer at a glance than the last green build-up lamp (RL11, 0.329 against 0.395), so the build-up lamps are now held under the shift red (0.242 against 0.329), and the limiter always implies the shift (RL6).

The cold reviewer ran once, at `a9e4406c`. The merged render at `497f930c` was pixel-identical to it (`diff`: dE 0.00). The RL11 change touches only the lit build-up lamps (sequence frames 20–27, state 04).

### Checklist (`CLUSTER_PROMPT.md` lines 1–44)
**A. Hard rules**
1. yes: no button mask in the module (`grep 0x[1248]000|0xF000|buttons`: no hit).
2. yes: every input is live telemetry or a setting. The inputs are rpm, max and idle rpm, throttle, gear, speed, lateral and longitudinal G, `num_cylinders` and `FaradayMandalaCylinders`. `num_cylinders` is 0 in every golden packet, so the count shows only when it is known (unverified offset, RESEARCH.md).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs`, `physics.rs` or `hardware.rs` (grep).
4. yes: `Box::new` appears only in `make`. `collect` and `format!` appear only in `physics.rs`'s test module (from line 247). `tracing` appears only in the setup-time asset loader. `warm_frames_do_not_allocate` passes (line 13).
5. yes: GPU 0.209 / 0.241 / 0.250 / 0.322 ms in the four states, 0.250 / 0.250 ms in the held shift and limiter, and the sequence p99 is 0.251 ms. Cockpit is the only view.
6. yes: the dash's own share (p50, dash minus scaffold) is 0.062 ms driving, 0.095 ms parked and 0.119 ms on dimmed frames (`## Live bench`, both reports with p99). The app's p99 is over 1 ms (1.179 ms), but the scaffold's is too (1.113 ms): a host matter, reported to the coordinator.
7. yes: rpm, speed and gear reach the screen in the frame. The held rpm is a 60 rpm backlash, not a filter.
8. yes: the dash draws only when the host calls it.
9. yes: no non-Rust source; bpy lives as strings in the recipe.
10. yes: 79 commits on the branch since `main`, all by `TJX <TJX@Ngage.com>`, with no trailer. `git grep` finds no real name, personal path, email, legacy build or retired design tool in the dash's files, recipe or assets.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes, at `4398c3a5`:
    - `cargo test -p fh6-clusters --lib faraday_mandala`: 41 passed, 1 ignored.
    - `cargo test -p asset-forge faraday_mandala`: 4 passed.
    - `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: clean.
    - `cargo fmt --all -- --check`: exit 0.
    - `cargo check --workspace --all-targets`: exit 0.
    - `cargo test -p fh6-clusters --test dash_gates`: 10 passed in 64.8 s.

**B. Rendering laws**
14. yes: colours are premultiplied linear, with no double alpha.
15. yes: widths are clamped and `max_rpm` is guarded; G5 passes in `dash_gates`.
16. yes: each plate lookup has a procedural fallback, loaded once in `new()`.
17. yes: MSDF text, `TabularSpeed`, and the user's display font for the gear and speed.
18. yes: off pixels are black (`stretch`: 0 px not off outside the envelope plus 40 px).
19. yes: no wall clock; goldens checked twice without a rewrite.
20. yes: colours come from palette roles and tokens.
21. yes: the metal and ring light are those of `optics.md` §7.

**C. Design**
22. yes: the gear and lamps come first, then the speed, then the band, the metal and the labels (glance below, V10).
23. yes: gear 13.9–17.8:1, speed 10.0–10.3:1, rpm 7.2–7.9:1, lit shift lamps 7.3–7.4:1 and lit build-up lamps 5.6–5.8:1, on the cockpit composites.
24. yes: drawn round (1920, 1835), inside the envelope; cockpit is the only view.
25. yes: RESEARCH.md names the benchmark (Kudrolli & Gollub 1996, R1–R8) and lists each departure.
26. yes: the dish, crown, two pods and logo are separate zones on black, joined by the necks the hardware has.
27. yes: the Blender plate reads at full frame (lip, channel, opal with the ComfyUI etch, lenses, crown, pods).
28. yes: only the lamps strobe on the limiter; the shift is steady; the gear flips in `sequence/`; static p95 ≤ 0.2.
29. yes: palette roles, the user's font and the logo zone come from the frame input.

**D. Workflow and assets**
30. no, and it cannot be fixed afterwards: the late order of earlier rounds (`## First closing review`, line 30). Fix round 5 went board first. Its last change, RL11, is a level and not a layout, and went to the board after the code (the v15 render on the notes board).
31. yes: the Penpot page `07 · FaradayMandala`, with the four state boards and the notes board.
32. yes: one bespoke Blender asset (the plates) and one bespoke ComfyUI asset (the opal etch, seed 73419) are used, each with its `ASSETS.md` row. The etch's striations are reported (fix round 5, finding 42).
33. yes: the plates are 1:1 at 4K, the masters are on D:, and HISTORY.md and TASK.md are current.
34. yes: every render, golden, bench, ComfyUI and Blender job ran through `gpu-lock` on the PC's card. The cloud spend before 2026-12-08 is in `## Assets and masters`.
35. yes: the direction check is in `## Direction check`; TJX gave no words on this dash.
36. yes: `mockups/FaradayMandala/index.html`, from `preview-export` at the final build.
37. yes: the 60 s bench at the final build, with `mock-udp` (6121 frames, receive → present p50 0.803 ms and p99 3.264 ms), and no jitter in `motion`.
38. yes: findings and yes/no answers only.
39. yes: V1–V26 below. V1, V2 and V5 are no, from earlier steps or the one blind run, and are reported.
40. see `## Review panel`.

**E. Visual quality bar and reuse**
41. no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late (as before).
42. AHP1–AHP12: AHP2 is no (the cold reviewer: "don't know"; a concept dash) and AHP1 is no (late, line 41). The rest are yes.
43. OOP1–OOP11: yes, apart from OOP9. The parked and dimmed CPU are measured in the live bench, but `preview-export` has no parked GPU state (request 7), so OOP9 is NOT ASSESSED for the GPU.
44. DGM1–DGM15:
    - DGM2 is no: static legends at the blur gate, the rule conflict (request 1).
    - DGM3 is no: on frame 06 the blind reader could not place the rpm at 80%.
    - DGM14 is no: the OSD close can replay a gear change (request 9).
    - The rest are yes.

**Rev limiter (`REV-LIMITER-SPEC.md` §4, RL1–RL22)**
- RL1 yes: the 11 crown lamps of the dish's own ring, with no added row.
- RL2 yes: the band and lamps change on the same frame (`the_band_turns_on_the_lamps_frame`).
- RL3 yes: emission inside the rendered lens, spilling onto the crown (`review/v15/lamps_x3.png`, `close15/lamps_build_shift.png`).
- RL4 yes: rest, build-up, shift and limiter are four different pictures (01, sequence 26, `h1_shift_held`, `h2_limiter_held`).
- RL5 yes: the held shift, settled (frames 18–41), has 0 px flashing. The crossing's settle tail (frames 13–17) leaves 10 single pixels.
- RL6 yes: `the_limiter_implies_the_shift_at_every_osd_shift_point`.
- RL7 yes: 30 frames between the shift and the limiter never strobe (`the_ring_is_steady_…`). The held shift holds for 30 frames.
- RL8 yes: the dash reads `Signals::on_limiter` and `shift_rpm`, with no limiter constants of its own.
- RL9 yes: both states land on the crossing frame, and the strobe's first frame is lit (test).
- RL10 yes: the lamps are lit on frame 42 (8600 rpm, still on the limiter) and dark on 43 (7510 rpm).
- RL11 yes: the shift lamps read 0.329 at a glance against the last build-up's 0.242 (test `the_shift_lamps_are_the_brightest_the_ring_shows`), on-phase 7.3:1.
- RL12 yes: the whole ring turns red, and the blind reader told build-up, shift and limiter apart.
- RL13 yes, over the held limiter (frames 45–71, 27 frames):
  - the 11 lamps only, 10 Hz, 3 on / 3 off, lit on the first frame;
  - 27 px tall;
  - worst 10° field 3403 of 21526 px²;
  - no halo pulses.
  - Rates of 3–6 Hz: shown for 27 frames, and no rate under 10 Hz is seen.
- RL14 yes: a 2 Hz breath under reduced flash (code and test), with the shift steady.
- RL15 yes: the red zone runs from `shift_rpm` to the max rpm (`draw_band`), and the redline arc ends at the limiter (`the_rev_arc_runs_from_zero_to_max`).
- RL16: NOT ASSESSED at limiters other than 8,700 (no unit test across limiters); reported.
- RL17: NOT ASSESSED: `Signals` has no no-shift-cue flag yet.
- RL18 yes: static p95 ≤ 0.2; unlit lenses are under the cap; live red shows only from stage 3.
- RL19 yes: build-up, shift and limiter read by count and brightness in each CVD panel.
- RL20 yes: the fill wraps the gear (the band round the dish turns the shift colour and holds steady at the shift); on the limiter the lamp strobe sits round the gear, with no gear pulse.
- RL21 yes: RESEARCH.md §6 lists the staging departure (concept dash; no TJX words).
- RL22 yes in part: the held shift and limiter are in the review set; a low- and high-rpm car have no test (RL16).

### Measurements (visual-review, CPU)
- **Glance** on the cockpit composites of all four states (`close15/glance_*`):
  - gear 13.9 / 17.2 / 17.8 / 17.0:1 (needs 7);
  - speed 10.0 / 10.3 / 10.1 / 10.1:1;
  - rpm 7.4 / 7.4 / 7.9 / 7.2:1 (needs 4.5): yes.
- **Lamps:** lit lamps 7.3–9.7:1. Unlit lamps (01, 02 and the unlit part of 04) carry no information.
- **Static** over the four states and the sequence: p95 ≤ 0.2 and dimmer than the live data: yes.
- **Stretch:** 0 px not off outside the envelope plus 40 px.
- **Flash 30–41:** the 11 lamps only, 10 Hz, 3 on / 3 off, tallest 27 px, worst field 3403 px²: yes. Over 27–41 there is one more area: the rpm digits stepping with the data in the pull (frames 27–29).
- **Motion:**
  - idle frames 6–9 are still, with no stall;
  - the one spike, at frame 10, is the data's step from idle to the pull;
  - in the held sequence the spike at frame 13 is the shift crossing.
- **CVD:** every state reads by count, brightness or position.

### Cold reviewer (once, packet `mockups/blind/9415/`, logo zone 280,154,320,56 masked)
It noticed the gear "4" first, then the cell pattern, then the speed pod. Display: "don't know". It took R1–R3 to be the source paper's pages, "different" in layout both ways round, with the honeycomb texture alike.

Glance read of 8 frames:
- the gear right on 8 of 8;
- the speed within 1 on 8 of 8;
- the lamps as each frame shows them;
- the rpm zone right on 7 of 8. On frame 06 (6984 rpm, 80%, high) it answered "at the mid/high border; don't know which side".

Its findings, and what was done:
- The lattice fills the dish to the gear and is busy; noise round the "3" when red. Not fixed: the lattice is the dash's instrument. The gear reads 17.0–17.8:1 over it.
- Broken blue fragments round the gear. Not fixed: these are the cells the gear's still zone cuts (as recorded in the earlier reviews).
- The unlit lamps look like rivets. Not fixed: unlit smoked lenses stay dark until their stage (RL18).
- Numerals 3–6 are squeezed between the crown and the ring. Not fixed: deliberate (finding 23).
- The "7" sits in a dark box at the right neck, and the amber band breaks there. Not fixed: the scale's gap at the neck is fix round 5, finding 8.
- The scale numerals and ticks are small and grey, and there is no ×1000 mark. Reported: the static-cap rule conflict (request 1). A ×1000 legend would be a board change, not made.
- "RPM" and "MPH" are tiny. Reported (finding 22, request 1).
- The cluster is small in the frame. Not fixed: the envelope is the catalog's.
- On the strobe's off phase the lamps are dark. Not fixed: that is the strobe; the red ring stays on.
- The pods are flat grey. Fixed in part (finding 2).
- The blurred cabin at the sides is the cockpit composite's backdrop.
- The rpm appears twice (arc and digits). Deliberate.

### Checklist (V1–V26)
- V1 no: the v15 plan on the notes board was written before v15's renders, but the closing expectations were not frozen again for this review. Reported.
- V2 no: no builder's cold description for v15; the cold reviewer's first look stands in. Reported.
- V3 yes: one fresh reviewer, once, with its findings above.
- V4 yes: the gear first.
- V5 no: the rpm zone was undecided on 1 of 8 frames (frame 06, at the 80% border). The gear, speed and lamps were right on 8 of 8. Reported; not asked again.
- V6 yes: gear, speed, rpm and lit lamps in all four states.
- V7 yes: build-up, shift and limiter (on and off) differ plainly in the squint view (`close15/glance_*/…_squint.png`).
- V8 yes: gear cap 116, rpm cap 44, speed cap 70, unit and label caps 28 and 22 (all ≥ 17.7 px).
- V9 yes: no digit flashes on the limiter hold (frames 30–41).
- V10 yes: labels fade first and the gear last.
- V11 yes (static).
- V12 yes: red only at the shift and limiter; every CVD panel reads.
- V13 no: "don't know" (a concept dash). Reported.
- V14 yes: the inventory of fix round 5 is measured on the render (the table above and `review/v15/`).
- V15 yes: blurred, the board and the render show the same masses.
- V16 yes: the v15 render is on the notes board beside the v14.1 boards; the zones are in place.
- V17 yes: chrome lip, gunmetal crown, pods and bezels, smoked PMMA lenses, etched opal, smoked windows; one key light.
- V18 yes: the materials checks that apply.
- V19 NOT ASSESSED: no optical glass on this dash.
- V20 yes (stretch).
- V21 yes: discrete signals change on the data's frame.
- V22 yes (flash 30–41 and the held limiter 45–71).
- V23 yes: the gear changes on frame 42 with no blank or doubled frame.
- V24 yes: every change is driven by the data.
- V25 yes: before against after (`docs/handover-shots/cluster-faraday_mandala-before_after.png`).
- V26 yes: goldens on WSL lavapipe, written, checked twice, byte-identical on a rewrite, no `.actual.png`.

### What the review set could not show
- The parked GPU time.
- The response label with a known cylinder count (unit-tested).
- Limiters other than 8,700 rpm (RL16).
- The hood view (the dash is cockpit only).

## Third closing panel (v15, on `4398c3a5`; checker 2026-12-09; held for fix round 6)

The six leads ran in parallel on the final build, once each. The checker ran once after them, on their answers. All answers, findings and images are in `D:\FH6\dashes\faraday_mandala\review\close_v15\panel\`: `seat1_design_director.md`, `seat2_hmi_ux.md`, `seat3_research_scout.md`, `seat4_tech_artist.md`, `seat5_rust_systems.md`, `seat6_qa.md` and `checker.md`.

### Each seat's answers (nos only; every other line it answered is yes or NOT ASSESSED, as in its file)

- **Design director** (`hmi-design-director`, hat 3C): no on 22, 26, 27, 42, 43, V10, V15, V16, V17, V18, AHP1, AHP2, AHP4, AHP12, OOP3, TV1, TV2 and TV6. V19 NOT ASSESSED (no glass). 11 other findings.
- **HMI/UX lead** (`hmi-ux-lead`): no on 22, 43, 44, V5, V6, V10, V11, OOP5, DGM1, DGM2, DGM3, DGM14 and TV6 (under 97% sure). OOP6 NOT ASSESSED (cockpit only). 9 other findings.
- **Research scout** (`research-scout-lead`): no on 42, 44, V13, V14, V16, AHP1, AHP2, DGM10, TV1 and TV6. V15 yes. DGM15 NOT ASSESSED. 9 other findings.
- **Technical artist** (`tech-artist-lead`): no on 27, 30, 32, 33, 41, 43, V17, V18 (M3, M7, W1), KPR1, KPR4, KPR7, KPR8, KPR9, OOP3, TV1 and TV6. OOP4 NOT ASSESSED. 7 other findings.
- **Rust systems lead** (`rust-systems-lead`): no on 7, 41, 43, 44, KPR5, KPR7, KPR8, OOP10, DGM14, TV1 and TV6. OOP9 and DGM15 NOT ASSESSED. `dash_gates` 10 passed; `review_panel_gate` failed only for this section. 11 other findings.
- **QA lead** (`qa-release-lead`): no on 13, 39, 40, 41, 42, 43, 44, V26, DGM13 and DGM14. OOP9, DGM15 and TV6 NOT ASSESSED. 8 other findings.
- **Checker** (`review-panel-checker`): 54 grouped findings.
  - **Confirmed:** 36.
  - **Confirmed in part:** 16 (2, 4, 10, 12, 13, 14, 21, 31, 32, 36, 39, 46 and others, as marked in `checker.md`).
  - **Not confirmed:** 1 (26, the arXiv v3 note, open).
  - **Conflicts settled:**
    - KPR9 → Rust systems' yes.
    - V15 → the design director's no.
    - AHP12 → the design director's no.
    - DGM10 → the research scout's no.
    - KPR5 → Rust systems' no.
    - Line 13 → QA's no.

### Findings (number · finding · raised by · checker), and what is done

Each confirmed finding is either fixed in fix round 6 below or reported with its reason. TJX's rule of 2026-12-08 holds: a confirmed hardware, asset, material or recreation gap is fixed, not reported.

| # | Finding | Raised by | Checker | Done |
|---|---|---|---|---|
| 1 | The rpm units "0" is static full ink (area 1, p95 0.927); `mod.rs:243` and fix-round-5 row 21 say otherwise | DD, HMI, RS, QA | confirmed | fix round 6 |
| 2 | The rpm readout runs up to 30 rpm low; glance_06 showed 6950 for 6984 (V5) | RS, HMI | in part | fix round 6 (with 1) |
| 3 | The build-up lamps sit under the band at the glance (22, V10, DGM1) | DD, HMI | confirmed | fix round 6 |
| 4 | Static labels and scale under the blur gate (V6, DGM2) | HMI | in part | fix round 6 |
| 5 | The dish's contours are constant-width hard hooks (OOP3, TV1, TV2) | DD, SC, TA, RS | confirmed | fix round 6 (kit `RingLight` profile) |
| 6 | Opal and etch not nameable at full frame; M3 cross-grain open | DD, TA, QA | confirmed | fix round 6 (plates) |
| 7 | The etch master has a seam cross and a tone step (KPR8) | TA, RS, DD, QA | confirmed | fix round 6 (etch master) |
| 8 | KPR9 | TA no, RS yes | supports RS | nothing to do |
| 9 | The "7" inlay reads as a decal (AHP12) | DD, HMI, TA | confirmed | fix round 6 |
| 10 | The right pod meets the scrim's feather | DD, HMI | in part | fix round 6 |
| 11 | The crown is brushed in straight lines | DD, TA | confirmed | fix round 6 (plates) |
| 12 | "MPH" touches its window; the fit test models 84 px | HMI | in part | fix round 6 |
| 13 | Upshift: dish dark on frames 43–44 | DD | in part | fix round 6 |
| 14 | The necks make one plate (line 26) | DD | in part (65–80 px, not 230) | reported: the necks are the design's joinery (v14f finding 2); a reading of the rule |
| 15 | No ×1000 legend | DD | confirmed | fix round 6 |
| 16 | V15 no; answered against the board | DD | supports DD | fix round 6 (answer against the reference) |
| 17 | The state boards lag v15 (V16) | DD, SC | confirmed | fix round 6 (boards redrawn) |
| 18 | V14: no v15 inventory | SC | confirmed | fix round 6 |
| 19 | Late goldens and KPR walk; cold reviewer "don't know" | all | confirmed | reported: cannot be fixed afterwards (V13 stays no) |
| 20–24, 27 | RESEARCH: B2 4.2° marked verified; B3 "phase-locked"; crown lamps called B1 against L3; L3 strobe text; 22 px cap not a departure; speed cap 70 and Exo 2 400 | SC | confirmed | fix round 6 |
| 25 | HANDOVER:812 layout text | SC | confirmed | fix round 6 |
| 26 | D4's arXiv v3 correction | SC | not confirmed (open) | fix round 6: labelled our reading |
| 28 | The twelve-fold pattern has no reference | SC | confirmed | reported (already) |
| 29 | Comments that disagree with the code | DD, HMI, SC, RS, QA | confirmed | fix round 6 |
| 30 | Stale handover text (:802, v13 findings, :672, :783, :640, per-line OOP/DGM) | all | confirmed | fix round 6 |
| 31 | The bench "head line" claim | RS, QA | in part | fix round 6 |
| 32 | `close15` measurements predate the final render | QA | in part | fix round 6 (re-measured on the final render) |
| 33 | Line 13: the real output is not quoted | QA | supports QA | fix round 6 |
| 34 | Line 39 yes while V1 and V2 are no | QA | confirmed | fix round 6 |
| 35 | Line 40 pending | QA | confirmed | this section |
| 36 | V26: the goldens not shown as opened | QA | in part | fix round 6 |
| 37 | DGM13: no adapter or test-result line | QA | confirmed | fix round 6 |
| 38 | DGM14: closing the OSD can replay a gear change | HMI, RS, QA | confirmed | reported: needs the host's OSD-close signal (request 9) |
| 39 | No breath test (RL14 "code and test") | RS, QA | in part | fix round 6 |
| 40 | The RL6 test cannot fail | RS | confirmed | fix round 6 |
| 41 | A test restates the draw formula | RS | confirmed | fix round 6 |
| 42 | `max_rpm` 0 stands a lattice | RS | confirmed | fix round 6 |
| 43 | Two bisections per frame | RS | confirmed | fix round 6 |
| 44 | KPR4/KPR5: bpy splice and private `render()` | TA, RS | confirmed | reported: request 11 added (a beauty-only `Scene::render` with a masters copy) |
| 45 | KPR7: four prebuild files unused | TA, RS | confirmed | reported (request 4) |
| 46 | HISTORY.md stale | TA | in part | fix round 6 |
| 47 | M7/OOP3: the lip catch line clips at 1.0 | TA | confirmed | fix round 6 (plates) |
| 48 | The band's start is a butt cap | TA | confirmed | fix round 6 |
| 49 | Superseded etch masters named without seeds | TA | confirmed | fix round 6 |
| 50 | `ASSETS.md` modified; handover uncommitted | TA, RS, QA | confirmed | commits name their paths; the ledger is never committed |
| 51 | Blind answers not stored per frame | HMI | confirmed | fix round 6 |
| 52 | Red before the shift (frame 26) | HMI | confirmed | fix round 6, or reported with the rev-limiter spec's reason |
| 53 | Hood fallback type under 17.7 px | HMI | confirmed | fix round 6 |
| 54 | TV1, TV2, TV6 | DD, HMI, SC, TA, RS, QA | TV1 no on finish; TV2 split; TV6 description confirmed, judgment open | TV1 and TV2 through 5, 6, 7, 11 and 47; TV6 reported for TJX's own look |

Seats: DD design director, HMI HMI/UX lead, SC research scout, TA technical artist, RS Rust systems lead, QA QA lead.

## Fix round 6 (v16): every confirmed finding of the v15 panel
The Project Lead's RESUME on 2026-12-09 said to fix the confirmed findings, with the visible ones going to the board first. The plan went onto the notes board first, as the text "Round 6 changes (closing panel v15)". The round was paused at 14:05 UTC that day, with the plan in TASK.md (`b7a85301`). It resumed at 14:18 UTC on the Lead's word ("get the queue moving").

The numbers below are those of the v15 panel's list (`## Third closing panel (v15)` above).

| # | Finding | What was done |
|---|---|---|
| 1, 2 | The rpm units "0" is static ink; the readout runs up to 30 rpm low | Fixed. The digits now show the raw rpm to the unit, held through a 60 rpm `Hysteresis` (`rpm_readout`, `rpm_shown`), so the units digit is live. Test `the_rpm_readout_shows_the_packet_to_the_unit_and_holds_through_the_bounce`. |
| 3 | The build-up lamps sit under the band at the glance | Fixed. `band_level()` returns 1.0 in cruise, `BUILD_BAND` 0.42 while lamps are lit, and `SHIFT_BAND` 0.34 from the shift point (v16b: at 0.5 and 0.4 the v16 render tied a lit build-up lamp and the band at 0.244 in state 04). Both the band and the ring use it, so the lamps lead from the first stage. A const assertion keeps the order. Test `the_band_steps_down_while_the_lamps_fill_and_again_at_the_shift`. |
| 4 | Static labels and scale under the blur gate | Reported (request 1). This conflicts with the 0.20 static cap; the legend and units are held at that cap. |
| 5 | The contours are constant-width hard hooks | Fixed in the kit. `RingLight` gains `soft` (the arc's ends roll off over an angle: `ring_share` in `paint.rs`, `ring_light` in `shape.wgsl`) and `base` (a faint glow round the whole ring). The record carries both in `colors[7].w` and `g1.yzw`. Covered by `optics.md` §7 and two kit tests. The dash uses `.soft(0.6°)` and a base of 8% of the arc's radiance. |
| 6 | Opal and etch not nameable at full frame; M3 cross-grain | Fixed in part by the plates (7, 11, 47). See the closing review's V17 and V18 for what reads now. |
| 7 | The etch master has a seam cross and a tone step | Fixed. The opal etch is now an untiled patch, `faraday_mandala_opal_patch` (seed 73419): `texture::make_patch` sends the SDXL base straight through the upscaler, with no seam repaint and no `make_seamless`. The centre crops at x and y 2048 show no cross or step (`review/v16plates/faraday_mandala_opal_patch*_crop_1748_1748_600x600.png`). |
| 9 | The "7" inlay reads as a decal | Fixed. A numeral that would land on a neck is left out (`numeral_on_neck`); the inlay is gone. Test `a_numeral_that_would_land_on_a_neck_is_left_out`. |
| 10, 12 | The right pod meets the scrim's feather; "MPH" touches its window | Fixed. The pods are `[465, 318, 150, 64]` with windows `[465, 296, 98, 36]` (x ±624) in `hardware.rs` and the recipe. The speed (cap 60) is right-aligned at x 595 with its unit (cap 24) at the right edge and the digits to its left. The fit test models km/h at 4.0 × the unit cap. |
| 13 | Upshift: the dish is dark on frames 43–44 | Fixed in v16c, in two steps. v16b: in v16, `REGROW_S` 0.3 left frames 43–46 flat, because the regrow front started 60 px outside the rim. Now the front starts half its width inside the rim (`metal_r − 30`) and runs over 0.2 s. That lit frames 45–47, but 43–44 stayed flat: the flip scaled the waves' height through 0 (sign 0.26 and −0.38 on those frames, about 0.05 px of height; traced frame by frame through the review telemetry). v16c: the flip now slips every wave's phase by half a wave over `FLIP_S`. The pattern turns into its negative through its quadrature at full height, so it is never flat; under reduced flash it does not slip. Board note first (Penpot `07 · FaradayMandala`, notes text). v16d: the v16c render lit frame 43, but frame 44 was 11% lit beside the gear, against 37.5% on frame 41 (frozen line 8). The regrowth front now starts at 0.55 of the metal radius (`REGROW_FROM`), so at least 70% of the dish is waved on its first frame; board note first. Test `the_dish_never_goes_dark_through_a_gear_change`: the waves keep their full height and the waved share is ≥ 0.65 on every frame of a change. |
| 15 | No ×1000 legend | Fixed. "×1000" (cap 28 below the 0) sits under the 0. Test `the_legend_sits_under_the_0_inside_the_envelope_and_off_the_pods`. |
| 16, 17, 18 | V15 answered against the board; the state boards lag; no v16 inventory | Fixed in the closing review below: V15 is answered against the reference, the v16 states are on new boards, and the inventory is measured on the v16 render. |
| 11 | The crown is brushed in straight lines | Fixed. The crown is `mat::spun(metal::GUNMETAL)`. The bpy snippet moves the crown's origin to the dish centre, because `build_extrude` puts it at the arc's vertex centroid and v16's first plate spun round that point. |
| 20–24, 27 | RESEARCH text | Fixed. B2 4.2° is marked "not verified". B3 is reworded. L3 gains the strobe and `on_limiter` text, and the crown lamps are no longer called B1. §6 gains departures 18 (22 px cap), 19 (speed Exo 2 400, cap 60), 20 (neck numerals and legend) and 21 (shared stage red from 93%, RL18). |
| 25, 30, 31, 33, 34, 36, 37 | Handover text | Fixed in the closing review below. |
| 26 | D4's arXiv v3 correction | Labelled as our reading in RESEARCH. |
| 29 | Comments that disagree with the code | Fixed. The module table, the `at_shift`, `hold_under` and `lift` doc comments, the halo comment (sigma about 5 px, spills to about R 208–252) and the physics test comment (§11.1, 22 px cap, 117 px). |
| 39, 40, 41 | Tests | Fixed. Added `under_reduced_flash_the_limiter_breathes_and_never_goes_dark`. The RL6 test now checks that the band colour is the shift colour and that every lamp is shift or unlit on the limiter. `lamp_stops` is shared by the draw and its RL11 test. |
| 42 | `max_rpm` 0 stands a lattice | Fixed. k is 0 unless `max_rpm` > idle + 1. Test `a_car_with_no_range_above_idle_leaves_the_surface_flat`. |
| 43 | Two bisections per frame | Fixed. The zoom is solved once per `(max_rpm, cylinders)` (`screen_wavenumber_at`). A test checks it matches the uncached form. |
| 46 | HISTORY.md stale | Fixed: v16 entry. |
| 47 | The lip catch line clips at 1.0 | Fixed. The lip chamfer's roughness is `LIP_CHAMFER_ROUGH` 0.08, and the catch line is a soft grey band (`review/v16plates/hardware_0_crop_880_230_80x120_x3.png`). |
| 48 | The band's start is a butt cap | Fixed. Both ends are feathered in four steps. |
| 49 | Superseded etch masters named without seeds | Fixed. They are in `D:\FH6\dashes\faraday_mandala\masters\comfyui\rejected\`, named by seed (73307, 73419, or "seed-unrecorded"), with a README. |
| 51 | Blind answers not stored per frame | Fixed in the closing review below. |
| 52 | Red before the shift (frame 26) | Reported. RL18 of the rev-limiter law allows the shared stage-3 red from 93%, before the shift (RESEARCH §6 departure 21). |
| 53 | Hood fallback type under 17.7 px | Fixed. The hood view drops the scale, the legend and the response line. |
| 14, 19, 28, 38, 44, 45, 54 TV6 | | Reported, as in the v15 panel's table. |

## Frozen expectations (closing review v16, written 2026-12-09 at 14:45 UTC, before any v16 render existed)
The answers below never edit these lines. A changed tolerance is logged with its reason before the re-check.

**Rank order.** First the gear and the lit lamps. Then the speed, then the rpm digits, then the band and ring, then the metal. The labels, scale and legend come last. At the glance (960×540, sigma 1.5), lit build-up lamps are brighter than the band in state 04 and in sequence frames 20–29.

**Inventory of fix round 6, with tolerances:**
1. Speed: right-aligned, with the unit's right edge at x 595 ± 2 (cockpit-local). Digit cap 60 ± 2, unit cap 24 ± 1. The unit stays at least 6 px inside its window on both sides, and the digits do not move when the count changes from 2 to 3 digits.
2. Rpm digits: equal to the packet's rpm to the unit at a steady pull (state 02 reads the exact rpm in the review key, ± 0). A 60 rpm bounce holds the last value.
3. Band level: about 0.5 of cruise while lamps are lit, and 0.4 from the shift (probe the band's median luminance in states 02, 04 and 03; ratios 0.45–0.55 and 0.35–0.45 against 02, with the same rpm-zone colour taken into account).
4. Ring contours: the lit arc's ends roll off over at least 2 px at 3x, not a 1 px step. A faint glow (the base, about 8% of the arc) lies round the whole ring, under the static cap.
5. A "×1000" legend under the 0, inside the envelope, off the pods and at least 17.7 px cap.
6. No numeral on a neck (no "7" in a box at the right neck).
7. Pods: outer edges at x ±699 or less from the anchor. The right pod's edge is clear of the scrim feather in the cockpit composite.
8. Upshift: contours visible on every frame from 42 to 50. No frame has the dish's lit share under half that of frame 41.
9. Band: both ends are feathered, with no butt cap at 3x.
10. Crown: the spun grain is concentric with the dish centre at 3x, with no straight brushing.
11. Lip: the catch line's p99 is under 0.98 on the plate. No clipped white run.
12. Opal etch: no cross or tone step through the dish centre. The etch can be named as a material at full frame, or it is reported.

**Key frames.** The limiter is reached at frame 29 or 30. The strobe runs over frames 30–41: only the 11 lamps, at 10 Hz, 3 on and 3 off. The gear changes at frame 42. The shift is steady.

**Levels.** Static p95 is at most 0.20. Off pixels outside the envelope plus 40 px: 0. Gear at least 7:1, speed at least 4.5:1, lit lamps at least 3:1 in all four states.

**TJX's rejection patterns, each to be checked on a named crop:**
- (a) nothing like the reference (the Faraday-wave photograph);
- (b) faint textures that show only at 2x;
- (c) one slab with blobs stuck on;
- (d) flat modern widgets;
- (e) murky or frosted glass (no glass on this dash: NOT ASSESSED).

## Fourth closing review (v16d, `68ae33f2`; held)
Final build v16d at `68ae33f2`, rendered on the RTX 3070 Ti under gpu-lock on 2026-12-09 (`mockups/FaradayMandala/review/render_head.txt`). Evidence is in `mockups/FaradayMandala/review/close16d/` (and `close16b/` for the lamp and band zones, unchanged since v16b) and `D:\FH6\dashes\faraday_mandala\renders\2026-12-09_v16\`. The expectations were frozen at 14:45 UTC, before any v16 render existed (`## Frozen expectations` above). The blind packet is `mockups/blind/16733/`, and its key is `D:\FH6\dashes\faraday_mandala\review\blind_key_16733.txt`.

Four renders came in this review, each after a fix that went to the board first:
- v16 (`f21e5cbb`): the dish went dark on the upshift, and a lit build-up lamp tied with the band at the glance;
- v16b (`f2d5097a`): the regrowth starts inside the rim, and the band is at 0.42 and 0.34;
- v16c (`3089a760`): the flip slips the phase at full height, which lit frame 43, but frame 44 was 11% lit;
- v16d (`68ae33f2`): the regrowth front starts at 0.55 of the metal radius.

**Tolerance changes logged before the re-check:** frozen inventory line 3 assumed band levels of 0.5 and 0.4. v16b set them to 0.42 and 0.34, because 0.5 tied a lit lamp with the band in the v16 render. The rank line of the frozen expectations (lit lamps over the band) is the test, and line 3 is answered against the new levels.

### Checklist (`CLUSTER_PROMPT.md` lines 1–44)
**A. Hard rules**
1. yes: no button mask in the module (`grep 0x[1248]000|0xF000|buttons`: no hit).
2. yes: every input is live telemetry or a setting. The inputs are rpm, max and idle rpm, throttle, gear, speed, lateral and longitudinal G, `num_cylinders` and `FaradayMandalaCylinders`. `num_cylinders` is 0 in every golden packet, so the count shows only when it is known (unverified offset, RESEARCH.md).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs`, `physics.rs` or `hardware.rs` (grep: no hit).
4. yes: `Box::new` appears only in `make` (`mod.rs`, the factory); no `format!` or `collect` in `mod.rs` or `hardware.rs`. `warm_frames_do_not_allocate` passes in `dash_gates` (line 13).
5. yes: GPU 0.208 / 0.239 / 0.249 / 0.321 ms over the four states; held shift and limiter 0.249 and 0.248 ms; sequence p99 0.249 ms. Cockpit is the only view.
6. yes: the dash's own share (p50, dash minus scaffold) is 0.018 ms driving, 0.062 ms parked and 0.084 ms on dimmed frames (`## Live bench`). The app's p99 is over 1 ms in every run, the scaffold's included: a host matter, reported to the coordinator.
7. yes: rpm, speed and gear reach the screen in the frame. The rpm digits show the packet's rpm to the unit, held through a 60 rpm bounce (`the_rpm_readout_shows_the_packet_to_the_unit_and_holds_through_the_bounce`).
8. yes: the dash draws only when the host calls it.
9. yes: no non-Rust source; bpy lives as strings in the recipe.
10. yes: 89 commits on the branch since `origin/main`, all by `TJX <TJX@Ngage.com>`, with no trailer (`git log --format`). No real name, personal path or email in the dash's files, recipe or assets.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes, at `68ae33f2` (real output):
    - `cargo test -p fh6-clusters --lib faraday_mandala`: 46 passed, 1 ignored.
    - `cargo test -p fh6-kit --lib ring`: 6 passed.
    - `cargo test -p asset-forge faraday_mandala`: 4 passed.
    - `cargo clippy -p fh6-kit -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: clean.
    - Workspace gate on ``68ae33f2` (log: the gate script `wsgate.sh`)`: `cargo fmt --all -- --check` exit 0, `cargo check --workspace --all-targets` exit 0, `cargo clippy --workspace --all-targets -- -D warnings` exit 0, `cargo test --workspace` exit 0 (50 test binaries; the clusters library 436 passed, 1 ignored; every other binary ok apart from `review_panel_gate`, which failed only because this section existed before `## Review panel` was written: the merge gate below reruns it on the final head).
    - `cargo test -p fh6-clusters --test dash_gates`: 10 passed in 54.8 s.

**B. Rendering laws**
14. yes: colours are premultiplied linear, with no double alpha.
15. yes: widths are clamped, `max_rpm` is guarded (k is 0 unless `max_rpm` > idle + 1, `a_car_with_no_range_above_idle_leaves_the_surface_flat`), and G5 passes in `dash_gates`.
16. yes: each plate lookup has a procedural fallback, loaded once in `new()`.
17. yes: MSDF text, `TabularSpeed`, and the user's display font for the gear and speed.
18. yes: off pixels are black (`stretch`: 0 px not off outside the envelope plus 40 px).
19. yes: no wall clock; the goldens were written once and checked twice on WSL lavapipe, byte-identical on a rewrite.
20. yes: colours come from palette roles and tokens.
21. yes: the metal and ring light are those of `optics.md` §7, which now documents `RingLight::soft` and `base`.

**C. Design**
22. yes: the gear and the lit lamps come first, then the speed, the rpm, the band, the metal and the labels (glance and V10).
23. yes: gear 13.9 / 17.2 / 17.8 / 17.0:1 (needs 7), speed 8.3 / 9.1 / 8.9 / 8.5:1, rpm 7.5 / 7.4 / 7.8 / 7.3:1 (needs 4.5), lit lamps 6.6–7.5:1 (03) and 5.5:1 (04), on the cockpit composites.
24. yes: drawn round (1920, 1835), inside the envelope (`stretch`: 0 px outside); cockpit is the only view.
25. yes: RESEARCH.md names the benchmark (Kudrolli & Gollub 1996, R1–R8) and lists each departure (§6, 1–21; §9, the v16c phase slip).
26. yes: the dish, crown, two pods and logo are separate zones on black, joined by the necks the hardware has.
27. yes: the Blender plate reads at full frame (lip, channel, opal with the ComfyUI etch, lenses, spun crown, pods).
28. yes: only the lamps strobe on the limiter; the shift is steady; the gear change slips and regrows with no dark frame (frozen line 8, below); static p95 ≤ 0.2.
29. yes: palette roles, the user's font and the logo zone come from the frame input.

**D. Workflow and assets**
30. no, and it cannot be fixed afterwards: the late order of earlier rounds (`## First closing review`, line 30). Every visible change of fix round 6, v16b and v16c went to the board's notes first.
31. yes: the Penpot page `07 · FaradayMandala`, with the v14.1 and v16 state boards and the notes board.
32. yes: one bespoke Blender asset (the plates, v16b) and one bespoke ComfyUI asset (the untiled opal patch, seed 73419) are used, each with its `ASSETS.md` row.
33. yes: the plates are 1:1 at 4K, the masters are on D:, and HISTORY.md and TASK.md are current.
34. yes: every render, golden, bench, ComfyUI and Blender job ran through `gpu-lock` on the PC's card, or on WSL lavapipe for the goldens. The cloud spend before 2026-12-08 is in `## Assets and masters`.
35. yes: the direction check is in `## Direction check`; TJX gave no words on this dash.
36. yes: `mockups/FaradayMandala/index.html`, from `preview-export` at the final build.
37. yes: the 60 s bench (`## Live bench`), with `mock-udp`, receive → present p99 2.532 ms; no jitter in `motion`.
38. yes: findings and yes/no answers only.
39. yes: V1–V26 below; each no is reported.
40. see `## Review panel`.

**E. Visual quality bar and reuse**
41. no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late (as before).
42. AHP1–AHP12:
    - AHP1 no (late; line 41).
    - AHP2 no: the cold reviewer said "don't know" (a concept dash; V13).
    - The rest yes: AHP11's square emblem sits in the logo zone, and AHP12's 3× macros of the lip, the diffuser and the lamp caps are in `review/v16plates/` and `close16d/` (`lamp_caps_03_x3.png`, `lip_diffuser_02_x3.png`).
43. OOP1–OOP11:
    - OOP1–OOP8, OOP10 and OOP11 yes: linear-space levels; the ring's soft edge; no static over 0.2; the lip catch line under 1.0 apart from about 5 px of glints; premultiplied edges.
    - OOP9: the parked and dimmed CPU is measured in the live bench (dimmed p50 0.655 ms). `preview-export` has no parked GPU state (request 7), so OOP9 is NOT ASSESSED for the GPU.
44. DGM1–DGM15:
    - DGM2 no: the static legends sit under the blur gate, a rule conflict with the static cap (request 1).
    - DGM3 yes: the blind reader placed the rpm zone right on 8 of 8 frames.
    - DGM13 yes: the goldens are on WSL lavapipe (the Vulkan switch in the adapter, reverted after each run; `0 files differ`).
    - DGM14 no: the OSD close can replay a gear change (request 9).
    - The rest yes.

**Rev limiter (`REV-LIMITER-SPEC.md` §4, RL1–RL22)**
- RL1 yes: the 11 crown lamps of the dish's own ring, with no added row.
- RL2 yes: the band and lamps change on the same frame (`the_band_turns_on_the_lamps_frame`).
- RL3 yes: emission inside the rendered lens, spilling onto the crown.
- RL4 yes: rest, build-up, shift and limiter are four different pictures (01, sequence 26, `h1_shift_held`, `h2_limiter_held`).
- RL5 yes: the held shift is steady (no flashing area over frames 18–41 of the held sequence).
- RL6 yes: `the_limiter_implies_the_shift_at_every_osd_shift_point`, which also checks the colours on the limiter.
- RL7 yes: the ring never strobes between the shift and the limiter.
- RL8 yes: the dash reads `Signals::on_limiter` and `shift_rpm`, with no limiter constants of its own.
- RL9 yes: both states land on the crossing frame, and the strobe's first frame is lit.
- RL10 yes: the lamps are lit on frame 42 (8600 rpm, still on the limiter) and dark on 43 (7510 rpm).
- RL11 yes: the shift lamps are the brightest the ring shows (`the_shift_lamps_are_the_brightest_the_ring_shows`, with `lamp_stops` shared with the draw).
- RL12 yes: the whole ring turns red, and the blind reader told the stages apart (8 of 8 frames read as their frame shows them).
- RL13 yes: over 30–41, only the 11 lamps flash: 10 Hz, 3 on / 3 off, tallest 27 px, worst 10° field 3403 of 21526 px².
- RL14 yes: a 2 Hz breath under reduced flash, which never goes dark (`under_reduced_flash_the_limiter_breathes_and_never_goes_dark`).
- RL15 yes: the red zone runs from `shift_rpm` to the max rpm, and the arc ends at the limiter.
- RL16: NOT ASSESSED at limiters other than 8,700 (no render across limiters; unit tests cover the stage maths). Reported.
- RL17: NOT ASSESSED: `Signals` has no no-shift-cue flag yet.
- RL18 yes: static p95 ≤ 0.2; the shared stage-3 red from 93% (RESEARCH §6, departure 21).
- RL19 yes: the stages read by count and brightness in each CVD panel.
- RL20 yes: the band round the dish is the fill, and it turns the shift colour and holds; the strobe sits round the gear.
- RL21 yes: RESEARCH.md §6 lists the staging departures (concept dash; no TJX words).
- RL22 yes in part: the held shift and limiter are in the review set; a low- and high-rpm car is not (RL16).

### Measurements (visual-review, CPU; `close16d/`)
- **Glance** on the cockpit composites of all four states (`close16d/glance_*`):
  - gear 13.9 / 17.2 / 17.8 / 17.0:1 (needs 7);
  - speed 8.3 / 9.1 / 8.9 / 8.5:1;
  - rpm 7.5 / 7.4 / 7.8 / 7.3:1 (needs 4.5): yes.
- **Lamps against the band** (`close16b/glance2_*` and `close16b/seq/`; the band levels are unchanged since v16b):
  - a lit build-up lamp 0.237 against the band's 0.220 on sequence frames 22–26, 0.311 against 0.200 on frames 28–29 and in state 03, and 0.244 against 0.224 in state 04. The lamps lead in every lit frame.
  - Lamp contrast 5.3–7.5:1 (needs 3).
  - The band against the brushed neck beside it measures 3.9:1 (02), 3.0:1 (03) and 2.7:1 (04). It is a rank-3 graphic: the rpm digits (7.3:1 and over) and the lamps carry the revs.
  - The ×1000 legend measures 2.3:1 under the blur gate: static, at the 0.20 static cap (request 1).
- **Upshift** (`close16d/upshift_sheet.png`; lit share beside the gear, three probes):
  - frame 41: 37.5–38.5%;
  - frame 42: 35.0–36.4%;
  - frame 43: 75.6–78.1%;
  - frame 44: 50.5–52.0%;
  - frame 45: 72.7–73.8%;
  - frames 46–50: 74.5–77.1%.
  - Before v16d, frame 44 was 11% in v16c; in v16 and v16b, frames 43–44 were flat.
- **Static** over the four states and the sequence: p95 ≤ 0.2 and dimmer than the live data: yes.
- **Stretch:** 0 px not off outside the envelope plus 40 px.
- **Flash 30–41:** the 11 lamps only, each at 10 Hz, 3 on / 3 off, tallest 27 px, worst 10° field 3403 of 21526 px²: yes.
- **Flash over the whole sequence (0–59):**
  - The general line is no (tallest 343 px, worst field 37862 px²): the lattice's contours move with the revs and with the gear change, and either threshold counts that.
  - The WCAG count (more than three flashes in one second) is yes, on at most 25% of any 10° field (worst field 14499 px²).
  - Only the lamps strobe.
- **Motion:** idle frames 6–9 are still; no stall and no spike to check.
- **CVD:** every state reads by count, brightness or position (`close16d/cvd*`).
- **GPU:** 0.208 / 0.239 / 0.249 / 0.321 ms over the four states, and a sequence p99 of 0.249 ms.

### Frozen inventory against the render (`## Frozen expectations`)
1. Speed: the unit's ink ends at x 592 (`close16d/speed_02_x3.png`). The layout edge is 595, and the 3 px between them is the "H"'s side bearing. The digits are cap 60 and the unit cap 24. The unit sits about 21 px inside its window. The digits keep their right edge from 2 to 3 digits (right-aligned, `TabularSpeed`). Matched, measured on the layout edge.
2. Rpm: state 02 reads 5200, the key's 5200 (`close16d/rpm_02_x3.png`), and the bounce holds (test). Matched.
3. Band level, with the tolerance changed as logged above: band luminance against state 02's 0.368 is 0.61 in 04 (build-up) and 0.54 in 03 (shift). That is over the frozen 0.45–0.55 and 0.35–0.45: the glance zone holds the band's blur and the metal's ring light, and 03 changes colour. **No** as frozen. The rank test it served is yes: the lit lamps lead the band in every lit frame (measurements above).
4. Ring contours: the arc's ends roll off over several pixels at 3x, with a faint base glow under the static cap (`close16/arc_end_x3.png`). The ring code is unchanged since v16. Matched.
5. "×1000" legend under the 0, inside the envelope and off the pods, cap 28: matched (test, and the upshift sheet).
6. No numeral on a neck: matched. There is no "7"; the cold reviewer noticed it missing.
7. Pods: the outer edges are at x ±624 (`hardware.rs`), clear of the scrim feather in the cockpit composite. Matched.
8. Upshift: contours on every frame from 42 to 50, and no frame under half of frame 41's lit share (lowest frame 44, at 50.5% against 37.5%). Matched, at v16d.
9. Band ends feathered in four steps, with no butt cap at 3x (`close16/band_end_x3.png`). Matched.
10. Crown: the spun grain is concentric with the dish centre (v16b plate, `review/v16plates/b/`). Matched.
11. Lip: the right lip's catch line peaks at 0.187. A few glints of about 5 px on the polished inner chrome reach 1.0, but there is no clipped white run (`review/v16plates/b/lip_*_x4.png`). Matched.
12. Opal etch: no cross or tone step through the centre (`review/v16plates/faraday_mandala_opal_patch*_crop_*`). At full frame the etch reads as a faint frosted opal only behind the cells; reported under V17 (fix round 6, finding 6).

### Cold reviewer (once, packet `mockups/blind/16733/`, logo zone 280,154,320,56 masked)
It noticed the gear "4" first. Second came the blue rpm arc and the cell pattern, then "118 MPH" and "5200". The display is "a driver's display of gear, speed, engine rpm and shift lights". Maker: "I don't know".

It took R1–R3 to be the source paper's pages, with a layout "different" both ways round; the only thing alike is "a round dish filled with a hexagonal cell pattern".

**Glance read of 8 frames.** Each answer against the key `D:\FH6\dashes\faraday_mandala\review\blind_key_16733.txt`:

| Frame | Key | Answer | Gear | Speed ±1 | Lamps as shown | Rpm zone |
|---|---|---|---|---|---|---|
| glance_01 | frame 39: 3, 92.5 mph, 8640, limiter (strobe off phase) | 3, 92, dark, limiter | yes | yes | yes | yes |
| glance_02 | frame 24: 3, 82.7 mph, 7638, high | 3, 83, partly lit, high | yes | yes | yes | yes |
| glance_03 | frame 50: 4, 95.9 mph, 6691, mid | 4, 96, partly lit, mid | yes | yes | yes | yes |
| glance_04 | frame 07: N, 0 mph, 900, low | N, 0, dark, low | yes | yes | yes | yes |
| glance_05 | frame 10: 3, 38.0 mph, 2600, low | 3, 38, dark, low | yes | yes | yes | yes |
| glance_06 | frame 21: 3, 71.3 mph, 6354, mid | 3, 71, partly lit, mid | yes | yes | yes | yes |
| glance_07 | frame 45: 4, 93.0 mph, 6420, mid | 4, 93, partly lit, mid | yes | yes | yes | yes |
| glance_08 | frame 34: 3, 92.5 mph, 8690, limiter (strobe on phase) | 3, 92, all lit red, limiter | yes | yes | yes | yes |

It read the zones from the digits, and said the arc's end could not be placed at glance size on 02, 03, 06 and 07.

**Its findings, and what was done:**
- No "7" on the scale; the orange redline arc breaks at the right bar. Not fixed: finding 9 left the neck numeral out on purpose. The redline's break at the neck is the scale's gap (finding 8).
- The scale numbers and "×1000" are small and dim. Reported: the static-cap rule conflict (request 1).
- The unlit lamps look like rivets, and the lamp arc spans 3 to 6 on the scale. Not fixed: unlit smoked lenses stay dark until their stage (RL18), and the 11 lamps are the crown's own ring, not a scale.
- The cells are a busy wallpaper behind the gear. Not fixed: the lattice is the dash's instrument, and the gear reads at 17:1 over it.
- The fill changes between frames. Not fixed: the pattern climbing with the revs is the signature moment (squares, hexagons, twelve-fold).
- "5200" sits high and right of "RPM". Not fixed: the pod's layout puts the label under the figure, as the board has it.
- The pods and bars are flat grey widgets. Not fixed: they are the Blender plate's gunmetal pods and brushed necks. At the glance's size the bevels do not show (rejection pattern (d) is answered on the 1:1 crop `close16d/rpm_02_x3.png`: bevel, brushed neck).
- glance_01 against glance_08: dark against lit at the same reading. Not fixed: the two strobe phases, as required (RL13).
- At the limiter the whole ring is red, and the rpm's place on the scale cannot be seen. Not fixed: the limiter state (RL12); the digits carry the rpm.
- The arc looks like a closed ring at glance size. Reported: the base glow (8%) and the ring's metal reflection close the circle at the blur gate. The band is rank 3, and the digits read 7.3:1 and over.
- The cluster is small in the frame, with tiny labels. Not fixed: the envelope is the catalog's; the labels are request 1.

### Checklist (V1–V26)
- V1 yes: the expectations were frozen at 14:45 UTC, before any v16 render (`## Frozen expectations`). Tolerance line 3 was changed and logged before the re-check.
- V2 no: no builder's cold description of v16d was written before the notes were opened; the cold reviewer's first look stands in. Reported.
- V3 yes: one fresh reviewer, once, with its findings above.
- V4 yes: the gear first.
- V5 yes: gear, speed within 1, the lamps as shown and the rpm zone right on all 8 frames (the table above).
- V6 yes: gear, speed and rpm in all four states, and the lit lamps at 5.3:1 or more. The band is a rank-3 graphic at 2.7–3.9:1 against its neck, and the static legend is at 2.3:1 (request 1); both are reported.
- V7 yes: build-up, shift and limiter (on and off) differ plainly in the squint view (`close16d/glance_*/…_squint.png`).
- V8 yes: gear cap 116, rpm cap 44, speed cap 60, unit cap 24, legend cap 28, labels cap 22 (all ≥ 17.7 px).
- V9 yes: no digit flashes on the limiter hold (frames 30–41).
- V10 yes: labels fade first and the gear last.
- V11 yes (static).
- V12 yes: red only from the shared stage-3 red (RL18) through the shift and the limiter; every CVD panel reads.
- V13 no: "don't know" (a concept dash). Reported.
- V14 yes: the frozen inventory is measured on the render (above). Line 3 is no as frozen; its tolerance was changed and logged.
- V15 yes: blurred, the reference's round dish of cells and the render's dish hold the same mass, a disc of lattice in a dark ring. The cold reviewer said "different" for the layout, both ways round: the cluster round the dish is the departure (RESEARCH §6).
- V16 yes: the v16 state boards are on the page, and the zones are where the board and `Geom` put them. The v16b, v16c and v16d changes are notes on the notes board, each written before the code.
- V17 yes in part: the chrome lip, gunmetal crown and pods, brushed necks, smoked PMMA lenses and smoked windows can be named at full frame, under one key light. The opal etch reads only as a faint frost behind the cells (finding 6, reported).
- V18 yes: the materials checks that apply (metal, lenses, brushed and spun grain at 1:1).
- V19 NOT ASSESSED: no optical glass on this dash.
- V20 yes (stretch).
- V21 yes: discrete signals change on the data's frame.
- V22 yes (flash 30–41).
- V23 yes: the gear changes on frame 42 with no blank or doubled frame. The slip and regrowth end within 0.2 s (12 frames), and the numeral itself does not morph.
- V24 yes: every change is driven by the data.
- V25 yes: before against after (`docs/handover-shots/cluster-faraday_mandala-before_after.png`, v16d).
- V26 yes: goldens on WSL lavapipe, written, checked twice, byte-identical on a rewrite, no `.actual.png` for this dash.

### What the review set could not show
- The parked GPU time (request 7).
- The response label with a known cylinder count (unit-tested).
- Limiters other than 8,700 rpm (RL16).
- The hood view (the dash is cockpit only).

## Fourth closing panel (v16d, `68ae33f2`; run 2026-12-09 18:00–18:30 UTC; held for fix round 7)

The six seats ran once, at the same time, on the v16d build. Each had the brief from `references/panel.md` lines 40–45 and its own lines from the table at lines 29–34. The checker then opened every finding's evidence again.
- Design director (hat 3C): `hmi-design-director`.
- HMI/UX: `hmi-ux-lead`.
- Research scout: `research-scout-lead`.
- Technical artist: `tech-artist-lead`.
- Rust systems: `rust-systems-lead`.
- QA: `qa-release-lead`.
- Checker: `review-panel-checker`.

The seats' findings and evidence paths are kept in `D:\FH6\dashes\faraday_mandala\review\close_v16\panel16d_findings.md`, with the golden logs (`goldens16.log`, `goldens16d.log`) and the workspace gate log (`wsgate16d.log`). Findings and confirmed or not confirmed only.

### The checker's answers

**Look: confirmed, to be fixed in fix round 7 (board first, then the plate or the code)**
1. Lit lamps are dimmer than the speed and rpm digits at the blur gate, in 04 (lamps 0.19–0.29 against speed 0.387) and in 03 (0.26–0.39 against 0.412). Line 22 and V10 are no, not yes (D1, U1).
2. The opal diffuser and its ComfyUI etch cannot be named at full frame. Lines 27 and 32 are no (D2, T1, T3, TA2).
3. The necks, pods and spun parts read flat: knife-edged necks with no fillet, bevel or contact shadow; even-grey pods; no cross-grain streak on the crown or channel (D2, D3, D8, T1, T6, TA3, TA4).
4. The pod windows are an even `#2D2D2E` in the plate under 95% painted black, so no smoked-glass material shows (TA1).
5. The limiter band reads salmon (`#8E5D53`, OKLCH C 0.067), the lamp cores pink-white and the build-up greens mint, from `lamp_stops` mixing toward the ink. The band is pale steel blue against the board's cyan (D9, D10, D15).
6. "RPM" sits under its digits and "MPH" inline after its own (D14).
7. The hexagon state reads as hex-nut sockets, and frame 14 as a dot matrix with glints at 1.0 (D16).
8. Stray blue contour fragments at R 90–120 round the gear (S12, in part; the cause is not proven).
9. The "3" crowds the lowest left lamp, and the crown reads as a ring of the scale (D12, in part).
10. A fading amber lamp a side on frame 44 that frame 45 does not have, at the same 6420 rpm (U6).
11. The band head reads 2.9:1 against its own channel at frame 56 (U2).
12. DGM7: red 4.0–4.3 Hz flashes of about 3841 px inside the dish over frames 0–59, which reduced flash does not touch. The WCAG count is yes (worst field 14499 px²). Whether this is flicker or the contours sweeping during the scripted pull is not settled (S5).
13. The capsule, round centre, capsule mass echoes the LiquidGlass golden (D18, in part).

**Look: confirmed, already a recorded departure**
- The missing "7" and the arcs cut at the right neck (D7, D11, D8; RESEARCH §6 item 20).

**Code: confirmed**
- The OSD close replays the flip (U4, S6; DGM14 no, request 9), and the comments at `mod.rs:131-133` and `1053-1054` say it does not (U7).
- An unverified cylinder count from the packet drives the wavelength and prints "<n> CYL" (S1).
- Reduced flash switched on mid-flip drops the slip in one frame (S14).
- `RESUME_DT` relies on the host's `MAX_DT` with no test pinning the two (S15).
- The recipe patches the hero library (T7, S16, TA10).
- `figure_zone` reads `layout.view` while `draw` reads `self.view` (S18).
- The plate hand-over's edge alpha (TA13, in part; no render shows it).
- A cockpit-only dash can be picked for the hood, where the unit cap is 16.3 px (U10).

**Record: confirmed**
- The benchmark reading in RESEARCH.md:20 does not describe R1 Fig 1a, and no departure is logged for it (R1). There is no reference-against-render sheet, and the V15 and V16 yes answers cite none (D4, R3, R16).
- No v16 board export or IDs; README.md:8 still calls v14.1 current (D5, R4, D17).
- `HISTORY.md` and `TASK.md` are stale (T4, TA8).
- "Shared places touched" omits `f21e5cbb` (kit `paint.rs`, `painter.rs`, `shape.wgsl`, `optics.md`, `hero/texture.rs`) (S3, S9, TA9).
- `optics.md:230` has no source and broken TeX (S2). `optics.md:454` states S36's 4.2° and 30 lamps as fact (R5, R11).
- The bench numbers at closing lines 6, 37 and 43 are stale or wrong, and the bench binary is not tied to a commit (S7, Q1–Q4).
- Closing line 13 reports the workspace tests as exit 0; the log shows exit 101, and cargo stopped at `review_panel_gate`, so the later binaries were not shown (S19, Q5, C1).
- The golden proof (`goldens16.log`) is not cited, and no golden review image or diff exists (Q6, Q9, V26 no).
- Request 2 and the sibling note at "What sibling dashes must know" are stale (S10). Requests 5 and 6 are stale (Q7).
- The v13 "## Review findings" section is unlabelled and contradicts v16d (S8).
- RESEARCH: the domain-wall claim (R6), `REGROW_FROM` (R7), the old flip text (R8), the byte-228 note (R12), uncited verbatim support (R13), the superseded §11 figures (R15).
- "Changes from the real display" is stale (R14).
- The ledger: the crown's material (TA5), the licence (TA14), the refiner (TA15); the recipe's own docs (TA6), the prompt's "seamless tileable" (S17); the plate p95 figure (TA7); RESEARCH.md:192 (TA16).
- `static` areas over the cap not named (U3). RL10's "dark on 43" is wrong (U5). The legend cap is 20, not 28 (U8). The blind reader's raw text is not stored (U11). B1–B4 were not measured again (R2).
- Already reported: the late five-golden notes and reuse walk (D6, T2, T5), the unused prebuild files (T8, S4, TA11), the opal vetting crop off the sampled area (TA12), the parked/dimmed GPU number (Q8).

**Not confirmed**
- Pods and crown at p95 0.19, so re-render darker (D9 hardware part, D13): the metal measures 0.057–0.065. The 0.19 is the static label ink.
- The chaos trigger lacks a §6 line (R9): §6 item 8 records it.
- D4 is under-labelled (R10): it is already marked Cited.

**Where the seats disagreed**
- DGM7: no on its wording (look item 12); the WCAG count is yes.
- V26: no (record).
- DGM13: yes, from `goldens16.log`.
- TV1: no, on finish and hardware depth (look items 2–5). Legibility holds.
- TV6: settled neither way, and no seat was 97% sure.

### Decision
The dash does not merge at v16d. Look items 1 to 13 are visible gaps, and the Project Lead's instruction is that confirmed hardware or look gaps are fixed, not reported. Fix round 7 takes them board first, then the plate and the code, renders again, reruns the closing measurements, and runs this panel again on the final build. The record items are fixed in the same round.

## Fix round 7 (v17): the 13 confirmed gaps of the v16d panel

Board first: notes on the notes board, and red markup on the v16 boards 02, 03 and 04 (`D:\FH6\dashes\faraday_mandala\boards\v16_v17markup_*.png`). The Project Lead parked the round at 2026-12-09 19:00 UTC to save usage. TJX overrode the pause ("Yes, use it. Use everything you can right now"), and the round resumed at 03:20 UTC on 12-10. Seven renders came out of the round. v17 (`94cc79d5`, with the v17 plate) came first. v17b to v17e changed levels only, measured at the blur gate, and v17e was committed as `6ba3ebcb`. v17f and v17g (`fa01a9a6`) then stepped the key light down in the hexagon and square bands. Evidence is in `mockups/FaradayMandala/review/v17/` and `D:\FH6\dashes\faraday_mandala\renders\2026-12-09_v17\`.

| # | Gap | Fix | Measured on v17e (`6ba3ebcb`) | Closed |
|---|---|---|---|---|
| 1 | Lit lamps under the speed and rpm at the glance | Build-up lamps held at 0.98 of the shift colour's luminance (`build_cap`), with a wider core (`LAMP_CORE` 0.65). While a lamp is lit, the speed steps down to 0.56 and the rpm to 0.70. | Lamps 0.258–0.291 against speed 0.218–0.236 and rpm 0.232–0.254 (03, 04, frames 30, 45, 53, 56). Speed 5.1–5.7:1, rpm 4.6–5.4:1. | yes |
| 2 | The opal could not be named | `OPAL` 0.026, colour sd 1.0, bump (1.0, 0.8). The channel is then smoked 0.6 in code, so the band's head keeps its contrast (gap 11). | Etched grey grain shows on the unlit channel at 1:1 (`neck_opal_01_x2.png`). | yes |
| 3 | Flat necks, pods and spun parts | Necks 2.2 thick with a 1.4 bevel. Pods with a 1.6 bevel and the necks' grain. `GRAIN_SOFT` (70, 22, 0.25, 1.2). | Bevel catch lines on the pod bezels and necks (`plate_left.png`, `neck_opal_01_x2.png`) | yes |
| 4 | Grey windows under painted black | `WINDOW_ROUGH` 0.12 (piano black) and `WINDOW_SMOKE` 0.85 | The window's glass sweep shows (0.03 to 0.12 on the plate), and the digits keep 4.6:1 or more | yes |
| 5 | Salmon limiter band, pink and mint lamps | The band's hot middle keeps its hue; the lamp body is unlifted | Band in 03 OKLCH L 0.54 C 0.15 h 36 (#B54729); shift lamp h 35, C 0.17 | yes |
| 6 | Two label grammars | "RPM" inline after the digits, as "MPH" | Seen in 03 and 04 | yes |
| 7 | Hex-nut look of the hexagon state, and frame 14's white glint matrix (D16) | Ring soft edge 1.0° and base 0.04, which made no visible change (`dish_sheet.png`). Then `HEX_KEY_CUT` 0.75 and `SQUARE_KEY_CUT` 0.92 (from 0.75). | The cells lose their bolt-head glint (`dish_sheet_f.png`). Frame 14's dots are grey: dish p95 0.35, from glints at 1.0 (`f14_v17g.png`). The hex outline with its inner ring stays: a hexagon cell mirrors two 5° contours (RESEARCH R1/R3, the 5° facet). | **in part**: the glint matrix and the bolt heads are closed. The outline is reported, because closing it needs a departure from the research's 5° facet. |
| 8 | Stray contour fragments round the gear | The still zone's ease spans a wavelength | No fragment just outside the still zone in 02 and 03 | yes |
| 9 | The "3" crowds lamp 2 (D12) | Numerals keep 8 px from each lamp. One that would come closer moves in up to 5 px or is left out. Test `the_scale_numerals_keep_clear_of_the_crown_lamps`. | The "3" and "6" sit clear of the lamps in 03 and 04 | yes |
| 10 | Lamp release tail (U6) | The house `ShiftLights` behaviour | — | reported (request 15) |
| 11 | Band head 2.9:1 | `BUILD_BAND` 0.7, `SHIFT_BAND` 0.40, `CHANNEL_SMOKE` 0.6 | Head over its own channel: 3.6:1 in 04, 3.6:1 at frame 53, 3.1:1 at frame 56 | yes |
| 12 | Dish flicker (DGM7) | Ring soft edge 1.0° | WCAG count, more than three flashes in one second on at most 25% of a 10° field: yes (worst field 20184 of 21526 px²). The tool's faster-than-3 Hz area check: no (worst field 41675 px², moving 1-frame contour pixels, "1 on / 14 off"). | **no**, reported: the moving contours are the dish's data |
| 13 | Silhouette echo (D18) | — | The dish, crown, necks and pods are this dash's own | reported in part |

## Fifth closing review (v17g, code `fa01a9a6`, merge head `08dc7eda`)
The final build is v17g. Its code is `fa01a9a6`, and the merge of `origin/main` (`979b2515`, Gt7CockpitPro only) changes nothing in this dash. It was rendered on the RTX 3070 Ti under gpu-lock on 2026-12-10 at about 04:30 UTC. Evidence is in `mockups/FaradayMandala/review/v17/`, `D:\FH6\dashes\faraday_mandala\renders\2026-12-09_v17\` and `D:\FH6\dashes\faraday_mandala\review\close17\`.

**Expectations.** No new expectations were frozen for this round. The v16 expectations (14:45 UTC 12-09) stand, and the v17 renders were opened during the fix round's measurements. The rank line (lit lamps over speed, rpm and band) is the test.

**Tolerance changes logged before the re-check:**
- Band levels: 0.7 build-up and 0.40 shift, with the channel smoked 0.6. v16 had 0.42 and 0.34 and no smoke.
- Readouts step down while a lamp is lit: speed to 0.56, rpm to 0.70.

The blind packet is `mockups/blind/1710/`, and its key is `D:\FH6\dashes\faraday_mandala\review\close17\blind_key_1710.txt`. The cold reviewer's raw answer is in `D:\FH6\dashes\faraday_mandala\review\close17\cold_reviewer_1710.md`.

### Checklist (`CLUSTER_PROMPT.md` lines 1–44)
**A. Hard rules**
1. yes: no button mask in the module (grep `0x[1248]000|0xF000|buttons`: no hit).
2. yes: every input is live telemetry or a setting. Only the OSD setting's cylinder count is printed (v17, S1); the packet's count still sets the wavelength.
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs`, `physics.rs` or `hardware.rs`.
4. yes: no per-frame allocation. `numeral_radius` and `numeral_lamp_gap` are iterator folds with no collect. `warm_frames_do_not_allocate` passes in `dash_gates`.
5. yes, GPU from `preview-export` at v17g:
   - 02: 0.246 ms; 03: 0.255; 04: 0.327.
   - Held shift 0.256 and limiter 0.255.
   - Sequence p50 0.252, p99 0.256.
6. yes, at `08dc7eda` (`## Live bench`). The dash's own CPU share at p50 is 0.066 ms driving, 0.049 ms parked and 0.082 ms dimmed, each under 0.3 ms. The app's p99 is over 1 ms in every run, the scaffold's included: a host matter, reported.
7. yes: rpm, speed and gear reach the screen in the frame. The rpm digits show the raw rpm through a 60 rpm hysteresis.
8. yes: the dash draws only when the host calls it.
9. yes: no non-Rust source.
10. yes: every commit on the branch is by `TJX <TJX@Ngage.com>` with no trailer. No real name, personal path or email in the dash's files.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes, at `08dc7eda` (the merge head plus docs), on 2026-12-10 at 04:24–04:32 UTC under gpu-lock's build lane: `cargo fmt --all -- --check` exit 0; `cargo check --workspace --all-targets` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test --workspace --no-fail-fast` exit 0, with 50 test binaries reporting ok and none failing; `cargo test -p fh6-clusters --test dash_gates` 10 passed. Logs: `D:\FH6\dashes\faraday_mandala\review\close17\wsgate17.log` and `D:\FH6\dashes\faraday_mandala\review\close17\wstest17.log`. The full image goldens run on lavapipe separately (line 19).

**B. Rendering laws**
14. yes: colours are premultiplied linear. The channel smoke and the window smoke are black at an opacity, drawn before the additive light.
15. yes: widths are clamped, `max_rpm` is guarded, and G5 passes in `dash_gates`.
16. yes: each plate lookup has a procedural fallback.
17. yes: MSDF text, `TabularSpeed`, and the user's display font.
18. yes: off pixels are black (`stretch`: 0 px outside the envelope plus 40 px).
19. yes: the goldens were written once on WSL lavapipe, checked twice and rewritten byte-identical (`close17\goldens17.log`). The full image run fails only `ValkyrieLmp1`, as on `main` (request 12; its `.actual` files are in `close17\valkyrie_main_red\`).
20. yes: colours come from palette roles and tokens.
21. yes: the metal and ring are those of `optics.md` §7. The soft edge and base glow are marked a design model since v17.

**C. Design**
22. yes: gear first, then the lit lamps, then speed, rpm, band, metal and labels. Lamps at the glance are 0.258–0.291, speed 0.218–0.236 and rpm 0.232–0.254 in 03, 04 and frames 30, 45, 53 and 56.
23. yes:
    - gear 13.9–17.8:1;
    - speed 5.1–8.8:1;
    - rpm 4.6–6.8:1;
    - lit lamps 5.7–6.0:1;
    - band head over its own channel 3.1–3.6:1 (04, frames 53 and 56).
24. yes: drawn round (1920, 1835) inside the envelope; cockpit only.
25. yes: RESEARCH.md names the benchmark (Kudrolli & Gollub 1996) and lists each departure (§6, 1–24).
26. yes: the dish, crown, pods and logo are separate zones on black, joined by the necks.
27. yes: the v17 plate reads at full frame:
    - bevelled pods with brushed bezels;
    - piano-black windows with a glass sweep;
    - brushed necks;
    - a grained opal channel;
    - smoked lenses on a spun crown.
28. yes: only the lamps strobe; the shift is steady; the gear change has no blank or doubled frame (`review/v17/gear_change.png`); static p95 ≤ 0.19.
29. yes: palette roles, the user's font and the logo zone come from the frame input.

**D. Workflow and assets**
30. no, and it cannot be fixed afterwards: the late order of earlier rounds. Every visible change of round 7 went to the board first, except the key-light cut (v17f/g), which went to the notes after the code. That exception is recorded on the board.
31. yes: Penpot page `07 · FaradayMandala`: the v16 boards with the v17 markup on 02, 03 and 04, and the notes board.
32. yes: the bespoke Blender plate (v17) and the ComfyUI opal patch (seed 73419), each with its `ASSETS.md` row. The upscaler licence and the refiner are recorded.
33. yes: Tools · Asset check passed the v17 plate (Check 1, 2026-12-10 about 04:00 UTC, `D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`). A10: keys 0, 1 and 2 p95 0.138, 0.140 and 0.142 under the 0.20 cap. Yes on the opal, the windows, the necks and the crown. A9 is NOT ASSESSED until the merge.
34. yes: every render, plate, golden and bench ran through `gpu-lock`, on the PC's card or on WSL lavapipe.
35. yes: the direction check is in `## Direction check`; TJX gave no words on this dash.
36. yes: `mockups/FaradayMandala/index.html`, from `preview-export` at v17g.
37. yes: `## Live bench`, run at `08dc7eda` with the binaries built at that head. It covers driving, parked and dimmed against the scaffold AbyssalShearBloom.
38. yes: findings and yes/no answers only.
39. yes: V1–V26 below; each no is reported.
40. see `## Fifth closing panel (v17g …)`.

**E. Visual quality bar and reuse**
41. no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late (as before).
42. AHP1 no (late). AHP2 yes: the blind reader called the dash a driving cluster and named no maker. The rest yes.
43. OOP1–OOP8, OOP10 and OOP11 yes. OOP9: the parked and dimmed CPU is in `## Live bench`; the parked GPU number is NOT ASSESSED (request 7).
44. DGM1–DGM15:
    - DGM2 no: static labels under the blur gate (request 1).
    - DGM7: the WCAG count is yes, the faster-than-3 Hz area check no (fix round 7, gap 12).
    - DGM13 yes: lavapipe goldens.
    - DGM14 no: the OSD close can replay a gear change (request 9).
    - The rest yes.

**Rev limiter (RL1–RL22)**
- RL1–RL9, RL11–RL15 and RL18–RL21 yes, as at v16d. RL13 at v17g: over 30–41 only the 11 lamps flash, at 10 Hz, 3 on / 3 off, tallest 29 px, worst 10° field 3888 of 21526 px².
- RL10 yes: the lamps are all lit on frame 42 (8631 rpm, on the limiter). On frame 43 (7510 rpm, 4th gear) they are partly lit, at the build-up stage for that rpm. The v16d text said "dark on 43", which was wrong (U5).
- RL11 yes: the test `the_shift_lamps_are_the_brightest_the_ring_shows`; build-up lamps are held at 0.98 of the shift luminance.
- RL16 and RL17: NOT ASSESSED (no render across limiters; no no-shift-cue flag).
- RL22 yes in part.

### Measurements (visual-review, CPU; `review/v17/`)
- glance (cockpit composites):
  - 01: gear 13.9:1, speed 8.0:1, rpm 6.8:1.
  - 02: gear 17.7:1, speed 8.8:1, rpm 6.7:1.
  - 03: gear 17.8:1, speed 5.2:1, rpm 5.2:1, lamps 6.0:1.
  - 04: gear 17.0:1, speed 5.1:1, rpm 4.6:1, lamps 5.9:1, band head 3.6:1.
  - Frames 53 and 56: band head 3.6 and 3.1:1; lamps 0.258 over speed 0.234–0.236 and rpm 0.237–0.254.
- static (four states): every area's p95 is 0.190 or under. The largest are the dish (8432 px, p95 0.164), the legend row and the scale. No area is over the cap.
- stretch: 0 px not off outside the envelope plus 40 px.
- flash 30–41: yes (above).
- flash 0–59:
  - WCAG count yes (worst field 17386 of 21526 px²);
  - faster-than-3 Hz area check no (worst field 39988 px²: the dish's moving contours at "1 on / 14 off");
  - the rpm and speed digits counting through the pulls.
- motion: idle frames 6–9 still; 0 stalls, 0 spikes.
- cvd 03 and 04: the stages read by count and brightness.
- hue: band in 03 #B54729 (OKLCH C 0.151, h 36); shift lamp #EA6746 (C 0.170, h 35).
- frame 14 dish: p95 0.35, max 1.0 in a few glint pixels.
- goldens against the v16d goldens: mean dE 0.86–1.45 (`review/v17/golden_diff/`). Every change is a round-7 change: the plate, the levels, the numerals and the key light.

### Cold reviewer (once, packet `mockups/blind/1710/`, logo zone 280,154,320,56 masked)
- First noticed: the gear "4", then the honeycomb dish, then the speed and rpm. It read the display as a driving cluster.
- Recognition: "don't know".
- Blind read: gear and rpm zone right on all 8 frames; speed within 1 mph on all 8; lights as each frame shows them. Frame 38 is the strobe's off phase, read as dark with the dial red.
- References: the Kudrolli and Gollub pages, "different" both ways, with the dish's honeycomb the only shared feature. It noted that the references are not a car display.
- Findings, each marked fixed, reported or a departure:
  - No "7": a departure (§6 item 20).
  - The redline arc is split by the right neck: a departure.
  - The unlit lamps look like "ball bearings or rivets, not lamps": reported, a plate look to take to Tools · Blender with the next plate.
  - The numerals 3–6 sit tight between the lamps and the ring: in part; they keep 8 px from each lamp, and the ring is the band.
  - The necks are plain next to the dial: in part; they are bevelled and brushed (v17).
  - Small, dim labels: request 1.
  - The dish texture reads as noise behind the gear: the dish is the instrument (§1); reported.
  - The arc's end is hard to place: the arc is the rpm's fill, and the digits carry the number.
  - At the limiter the lamps strobe, so one glance can catch them dark (RL13; the dial stays red).
  - A small blue segment at the right neck in frame 57: the band's arc cut at the neck (departure 20).

### Checklist (V1–V26)
- V1 no: no fresh frozen expectations for v17 (above).
- V2 yes: a cold description of the dish in `review/v17` crops before the references.
- V3 yes: one cold reviewer, once.
- V4 yes: the gear was noticed first.
- V5 yes: 8 of 8.
- V6 yes: all values above.
- V7 yes: the squint view separates rest, build-up, shift and strobe.
- V8 yes: gear cap 116, speed 60, rpm 44, numerals 20.
- V9 yes: no digit flashes over 30–41.
- V10 yes: the fade order holds (22).
- V11 yes: static p95 ≤ 0.19.
- V12 yes: cvd.
- V13 no: the reviewer named no display.
- V14 yes: the frozen inventory as at v16d.
- V15 yes: the dish's hexagon and square states, against R1 Fig. 1a.
- V16 yes: the board overlays (`board04_markup.png`).
- V17 yes: the plate's materials can be named at full frame.
- V18 yes.
- V19 NOT ASSESSED: no glass.
- V20 yes.
- V21 yes: motion.
- V22 yes: 30–41.
- V23 yes: gear change.
- V24 yes.
- V25 yes: the before diff, mean dE 11.06.
- V26 yes: the golden diff above.

### What the review set could not show
- The parked GPU time (request 7).
- Limiters other than 8,700 rpm (RL16).
- The hood view (the dash is cockpit only).

## Fifth closing panel (v17g, code `fa01a9a6`, reviewed at `1876c741`; run 2026-12-10 04:55–05:36 UTC; held for fix round 8)

The six seats ran once on the v17g build, with the brief from `references/panel.md`. The design director and the technical artist were filled in for hat 3C; the other seats used their own lines from the table.
- Design director (hat 3C): `hmi-design-director`.
- HMI/UX: `hmi-ux-lead`.
- Research scout: `research-scout-lead`.
- Technical artist: `tech-artist-lead`.
- Rust systems: `rust-systems-lead`.
- QA: `qa-release-lead`.
- Checker: `review-panel-checker`.

Each seat's no and NOT ASSESSED answers and every finding are in `D:\FH6\dashes\faraday_mandala\review\close17\panel17_findings.md`. The checker's answer to each is in `D:\FH6\dashes\faraday_mandala\review\close17\panel17_checker.md`. Findings and confirmed or not confirmed only.

### Confirmed, visible on the dash (fix round 8: board first, then the plate and the code)
1. The unlit lamp caps read as ball bearings: opaque grey spheres with a #343434 body (D4, T-L27, T-V17, T-V18 E1, T3 in part). The lit caps lose their surface highlight (D5, E2).
2. The opal cannot be named at full frame (D6, T-L27, W1). The ComfyUI etch barely shows under the lit band (T-L32, T4, in part).
3. The right window is a flat #282829 on the plate and #0A0A0B in the render. The glass sweep is on the left window only (T1, T2 in part).
4. The chrome lip's upper-left catch line is a static area of 967 px at p95 0.238, over the 0.2 cap, in every state. The closing review's "No area is over the cap" and its V11 yes were wrong (D1, U-V11, S7).
5. The hexagon cells still read as hex nuts (D3, T5). Frame 14 still shows a regular matrix of glints reaching 1.0 (checker C1).
6. Contour fragments and a closed ring at the still zone's edge in 02 and in frames 12 and 14 (S15, R4).
7. The shared `ShiftLights::follow` never releases to 0: the outer lamps, the build-up band level, the speed's step-down and `animating()` stay on after the first build-up (U1). Frames 44 and 45 show 6 and 4 full-colour lamps against a settled 2 (U3, R-AHP8, Q-V21, Q-V24, Q-DGM9).
8. There is no 120 rpm release at the shift point: the dash calls `update`, not `update_split` (U2).
9. The rpm digits flicker at 30 Hz at the held shift: `RPM_HOLD` 60 equals the 60 rpm wobble (Q3). The readout also lags slow pulls by up to 59 rpm (U8).
10. While lamps are lit, the speed is dimmer than the rpm: 0.238 against 0.261 in 03 (D7, U-L22, U4).
11. The data labels are 2.0–2.3:1 (U-V6, U-DGM2). A lit lamp is 2.8:1 against its crown in a tight box (D13).
12. Flash over frames 0–59: the audit is no, with red contours in the dish (S-DGM7). The checker did not confirm Q's yes.
13. No "7", and the arc is cut at the neck (D2, a recorded departure). The silhouette echoes LiquidGlass and the five-golden notes do not say so (D9, R5, in part).

### Confirmed, code and record
- The packet's cylinder count still drives the wavenumber (S-L2).
- `RingLight` soft and base have no source (S-L21).
- The panel gate reads the v16d panel (S1, Q1).
- The OSD comments are stale (S2, Q7).
- Reduced flash mid-flip jumps (S3).
- `RESUME_DT` is unpinned (S4).
- The kit's CPU mirror does not clamp `soft` (S5).
- A test restates constants (S14).
- The reference coarse sheet is "different" and no v17 sheet exists (R-V15). AHP2 was answered on the wrong test (R2, Q-L42).
- There is no frozen inventory for v17 (R-V14). The board is a v16 render (R-V16).
- RESEARCH: the planned test names (R6, in part), the stale geometry (R7), B3 cited for the crest (R8), the Fig. 1 caption (R9).
- The handover lacks the v16 and v17 board ids (D-L31).
- The cold reviewer saw v17e (R3, Q5).
- The render is not tied to a commit (Q4).
- The 01 GPU number is missing (Q-L5).
- Line 39 is yes while V1 is no (Q-L39).
- TASK and HISTORY are stale (T-L33, S11).
- `opal_patch_00002_` is unlisted (T7). The ledger says 0.137 against 0.138 (T8).
- The recipe overrides the hero library (S13) and four prebuild files are unused (KPR7), both reported.
- "Seamless tileable" is still in the prompt (S12, in part).
- The path's control characters (S8, Q6; fixed).
- There is no parked GPU number (Q8, OOP9).
- "As on main" was a branch run (Q9).
- RL10 gives the wrong frame-42 rpm (Q10).
- The golden log has no head (Q11, in part).
- The hood unit is 16.3 px (U6). The right pod sits at the scrim feather (U7).
- The shader path in "Shared places touched" is wrong (checker C2).

### Not confirmed
- U5: the end of the rpm fill measures about 4.4:1 at the glance, not 2.6:1.
- R10 (two sources unreachable) was not re-run.

### Decision
The dash does not merge at v17g. Items 1 to 6 are visible hardware or look gaps, and the Lead's instruction is no merge with visible hardware gaps reported. Fix round 8 takes them, board first: a new plate (smoked lens caps with a die, both windows in the sweep, the lip strip under the cap, the opal) through Tools · Asset check, and the code items 7 to 11 and the record items. Then a new closing review with a cold reviewer on the final build, and a new panel.

## Frozen expectations (closing review v18, written 2026-12-15 at 13:08 UTC, before any v18 render existed)
The answers below never edit these lines. A changed tolerance is logged with its reason before the re-check.

**Rank order.** Unchanged from v16: first the gear and the lit lamps. Then the speed, then the rpm digits, then the band and ring, then the metal. The labels, scale and legend come last. While lamps are lit, the speed's ink is at or above the rpm's (0.62 against 0.68 of their own light, so the speed glyph, the larger, reads brighter at the glance).

**Inventory of fix round 8 (the v17g panel's items), with tolerances:**
1. V-1 Unlit lenses: the median of the lens interior is at most #1A1A1A over black. One glint per lens at most, on the key side, no larger than 7 px across. No X or cross reads at 1:1.
2. V-1 Lit lenses: the key glint is visible over the lit core at 1:1 in state 03.
3. V-2 Opal: the band channel reads as milky glass at full frame, or it is reported. The band head stays at least 3:1 over its channel.
4. V-3 Right window: a soft sweep from upper left to lower right like the left window, with a luminance spread of at least 0.02 inside the window on the plate.
5. V-4 Lip: `static` marks no area over the 0.20 cap at p95 across the 4 states and sequence frames 10, 29, 45 and 59, or each area is named.
6. V-5 Cells: frame 14 has no glint matrix (the metal's peak stays under 0.9 outside the band and lamps). The hex outline is reported as the research's 5° facet.
7. V-6 Still zone: frames 12 and 14 show no closed ring or fragment within one wavelength outside the still radius.
8. Lamps: after the pull, the count on frames 44 and 45 equals that of a fresh cluster at the same rpm (zero release). At rest the strip is dark.
9. Shift: holds for rpm in 8319..8439 after it is reached (the tokens' 120 rpm).
10. rpm digits: still over the held shift (no digit in the flash map of frames 30–41 and 45–59).

**Key frames.** The limiter is reached at frame 29 or 30. The strobe runs over frames 30–41: only the 11 lamps, at 10 Hz, 3 on and 3 off. The gear changes at frame 42.

**Levels.** Static p95 is at most 0.20. Off pixels outside the envelope plus 40 px: 0. Gear at least 7:1, speed at least 4.5:1, lit lamps at least 3:1 in all four states (including a tight 26 px box on the top lamp). The data labels stay reported (static cap against 4.5:1).

**TJX's rejection patterns, each to be checked on a named crop:**
- (a) nothing like the reference (the Faraday-wave photograph);
- (b) faint textures that show only at 2x;
- (c) one slab with blobs stuck on;
- (d) flat modern widgets;
- (e) murky or frosted glass (the windows and lenses are smoked glass: checked on the window and lens crops).

## History: closing review (v18e, code `0c406184`, merged with `origin/main` at `b8008173`)
The final build is v18e. Its code is `0c406184`, on top of the merge of `origin/main` (`b8008173`: the Charm pendant, gpu-lock's merge priority and the hero-scrim recipes; nothing in this dash). It was rendered on the RTX 3070 Ti under gpu-lock (local lane, merge priority) on 2026-12-15 at about 15:12 UTC, from a clean tree: `render_head.txt` says `0c406184`, with 0 changed sources. Evidence is in `mockups/FaradayMandala/review/v18e/` (measurements; the v18b to v18d try renders are in `review/v18b/` to `review/v18d/`), `D:\FH6\dashes\faraday_mandala\renders\2026-12-15_v18e\` and `D:\FH6\dashes\faraday_mandala\review\close18\`.

**Expectations.** Frozen at 13:08 UTC in `## Frozen expectations (closing review v18 …)`, before any v18 render existed (commit `9cac9a12`). No tolerance was changed.

**What changed after the frozen expectations, in order (each one measured, then committed):**
- v18b (`c560992e`): every lens's interior is smoked like the windows (86% of the radius, 85% black), and each lens gets one small glint on the key side.
- v18c (`3b62e98d`): the unlit glint at 0.18. At 0.22, the v18b static check had two 4 px areas at p95 0.207. They are still there at 0.18, so they were not the glints (see V-4 below).
- v18d (`7afc9ba8`): a black veil over the still zone's ease (`VEIL`, opaque over 80% of the ease, then 0.3 at 95%, then clear), drawn after the metal's glass layer. Frames 02, 12 and 14 showed a closed ring at about R 120 and contour fragments where the ease cuts the ring-lit contours (V-6). The squares band's key was cut to 1.0 (V-5).
- v18e (`0c406184`): the key light off (`KEY_SHARE` 0) and the hexagon band's cut at 1.0. A scan of all 60 frames and 4 states inside R 185, with the gear box left out, found the twelve-fold mix of the pulls still putting a glint at 1.0 on every cell (frames 15 to 59, up to 860 px over 0.9 a frame). After the change no pixel is over 0.9, and the metal's peak is 0.409 in every frame (`review/v18d/` scans; the scan script is in the session scratchpad).
- A v18d try with the ring's angle following the slope was measured and dropped. It turned the square cells into X-chains, and the closed ring stayed.

The blind packet is `mockups/blind/1816/`, with its key at `D:\FH6\dashes\faraday_mandala\review\close18\blind_key_1816.txt`. The cold reviewer's raw answer is in `review\close18\cold_reviewer_1816.md`. A first cold reviewer ran on v18d (packet 1815, `cold_reviewer_1815_v18d.md`). v18e then changed the dish, so the reviewer of record is the one on the final build (finding Q5 of the v17g panel).

### Checklist (`CLUSTER_PROMPT.md` lines 1–44)
**A. Hard rules**
1. yes: no button mask in the module (grep `0x[1248]000|0xF000|buttons`: no hit).
2. yes: every input is live telemetry or a setting.
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in `mod.rs`, `physics.rs` or `hardware.rs`. The veil is a fixed-size tuple on the struct.
4. yes: no per-frame allocation. `warm_frames_do_not_allocate` passes in `dash_gates` (line 13).
5. yes, GPU from `preview-export` at `0c406184`:
   - 01: 0.227 ms; 02: 0.251; 03: 0.260; 04: 0.335.
   - Held shift 0.260 and held limiter 0.261.
   - Sequence p50 0.257, p99 0.261.
   - Every value is under 0.5 ms. 01 is now in the record (Q-L5).
6. yes: the dash's own CPU share (p50, the dash minus the scaffold) is under 0.3 ms: 0.284 ms driving, 0.126 parked and 0.112 on dimmed frames (`## Live bench`). The driving share is four times v17g's 0.066, but its `draw` row is 0.046 ms against the scaffold's 0.042 (v17g: the same order), so the rise is in the host's part of the frame on a loaded PC; it is reported, not fixed.
7. yes: rpm, speed and gear reach the screen in the frame. The rpm digits show the raw rpm through a 100 rpm hold (`RPM_HOLD`; Q3). The hold can trail a slow pull by up to 99 rpm: the blind reader read 6885 on frame 53 at 6984 rpm (U8, reported).
8. yes: the dash draws only when the host calls it.
9. yes: no non-Rust source.
10. yes: every commit on the branch is by `TJX <TJX@Ngage.com>` with no trailer. No real name, personal path or email in the dash's files.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes, at `0c406184` merged with `origin/main` (`b8008173`): `cargo fmt --all -- --check` exit 0, `cargo check --workspace --all-targets` exit 0, `cargo clippy --workspace --all-targets -- -D warnings` exit 0, and `cargo test -p fh6-clusters --test dash_gates` 14 passed. `cargo test --workspace --no-fail-fast`: 49 suites ok, 1598 tests passed; the one failure is `review_panel_gate`'s `every_closed_dash_has_its_review_panel_on_record` for this dash, because this closing review now stands without its `## Review panel` section. It turns green when the panel's section is written, before the merge. Logs: `D:\FH6\dashes\faraday_mandala\review\close18\wsgate18.log` and `wstest18.log`.
**B. Rendering laws**
14. yes: colours are premultiplied linear. The lens smoke, the channel smoke, the window smoke and the veil are black at an opacity, drawn before the additive light or over the metal.
15. yes: widths are clamped, `max_rpm` is guarded, and G5 passes in `dash_gates`.
16. yes: each plate lookup has a procedural fallback.
17. yes: MSDF text, `TabularSpeed`, and the user's display font.
18. yes: off pixels are black. `stretch` finds 0 px outside the envelope plus 40 px.
19. yes: the goldens were written once on WSL lavapipe at `0c406184` (the head printed from Windows into `goldens18.head`; Q11), checked twice with 0 actual files, and rewritten byte-identical. They are committed in `1f9a75f1`. The run over every dash on this branch fails only `ValkyrieLmp1` (request 12); its `.actual` files are in `D:\FH6\dashes\faraday_mandala\review\close18\valkyrie_red\`. BoschDdu passes with the shared `ShiftLights` change. Log: `review\close18\goldens18.log`.
20. yes: colours come from palette roles and tokens.
21. yes: the metal and ring are those of `optics.md` §7, with the soft edge and the base glow marked as a design model. `RingLight::soft` and `base` have no source in the literature: they are a design model, and `optics.md` says so (S-L21; recorded, not a physics claim). With the key off, the metal is lit by the ring and the studio map only.
**C. Design**
22. yes:
    - The rank order holds: gear 13.9–17.9:1, then the lit lamps (0.248–0.264 at the glance in 03 and 04), then the speed (0.241–0.422) and the rpm (0.225–0.340).
    - While lamps are lit the speed is at or above the rpm: 03 0.259 against 0.240, 04 0.241 against 0.225. D7 and U4 are fixed.
23. yes:
    - gear 13.9–17.9:1;
    - speed 5.0–7.8:1;
    - rpm 4.6–6.9:1;
    - lit lamps 5.6–5.8:1 (56 px box), 5.2:1 for the top lamp in the tight 26 px box in 03;
    - band head 3.5:1 over its own channel in 04.
    - In 04 the top lamp is unlit (build-up from the ends), so its 26 px box at 1.7:1 is an unlit lens.
    - The data labels stay at 2.3:1. They are reported under the static cap (request 1).
24. yes: drawn round (1920, 1835) inside the envelope; cockpit only.
25. yes: RESEARCH.md names the benchmark (Kudrolli & Gollub 1996) and lists each departure (§6). R7 and R8 are fixed in this round: the 22 px cap in the hostile-input table, the still zone's ease and veil, and the crest marked a design choice, not B3.
26. yes: the dish, crown, pods and logo are separate zones on black, joined by the necks.
27. yes in part: the v18b plate (Tools · Asset check Check 3, PASS) reads at full frame. The parts are:
    - bevelled pods with brushed bezels;
    - piano-black windows, each with its own glass sweep on the plate (right window p5–p95 0.033–0.092 on key 0, left 0.032–0.096; V-3);
    - brushed necks;
    - smoked flat lenses with a rim and one glint (V-1);
    - a spun crown.
    - The opal channel does not read as milky glass at full frame: it is a dark smoked track (V-2, reported below).
28. yes:
    - Only the lamps strobe: 11 areas, each 3 on and 3 off at 10 Hz.
    - The shift is steady.
    - The gear change has no blank or doubled frame.
    - Static p95 ≤ 0.19 in the four states. Two 4 px tick areas are at 0.207 across the sequence (V-4 below).
29. yes: palette roles, the user's font and the logo zone come from the frame input.
**D. Workflow and assets**
30. no, and it cannot be fixed afterwards. The v18b lens smoke and glint went to the Penpot notes board first (12-15). The v18d veil and the v18e key-off were measured in code first. Their note for the notes board could not be written: the Penpot writers penpot-1 and penpot-3 answered "No Penpot sessions are connected" at 15:43 UTC. The row is in Tools · Penpot's mailbox (`D:\FH6\orchestrators\mail\tools-penpot.md`), and the note goes on the board when a writer is up.
31. yes: Penpot page `07 · FaradayMandala` (page id `65dba100-933b-8017-8009-03d1c9ad1b9b`) has:
    - the v16 boards with the v17 markup on 02, 03 and 04;
    - the notes board (text `fb841ab2-9a5e-8070-8009-120737f71c3e`), with the round-8 notes of 12-10 and the 12-15 lens note (D-L31). The v18d/e note is pending (line 30).
32. yes:
    - The bespoke Blender plate is v18b (recipe `faraday_mandala::hardware_scene` at `37839364`).
    - The ComfyUI opal patch is seed 73419. `hero_faraday_mandala_opal_patch_00002_.png` and `_00003_.png` are later SDXL outputs of the same prompt in `masters\comfyui\`; they are not used, and are now listed (T7).
    - The plate's A10 p95 is 0.151 / 0.154 / 0.155 on keys 0 / 1 / 2 (Check 2). The per-cluster ledger `assets/clusters/faraday_mandala/ASSETS.md` (`37839364`) now gives the v18b plate's own values (key 0 p95 0.152), so the v17 pair of 0.137 against 0.138 is gone (T8).
33. yes: Tools · Asset check passed the v18b plate. Check 3 (2026-12-15) is a PASS for the whole plate, after Check 2's BACK on the lenses (the crossed X). The record is `D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`.
34. yes: every render, plate, golden and bench ran through `gpu-lock`, on the PC's card or on WSL lavapipe.
35. yes: the direction check is in `## Direction check`; TJX gave no words on this dash.
36. yes: `mockups/FaradayMandala/index.html`, from `preview-export` at `0c406184`.
37. yes: the live bench ran at the final code (head `1f9a75f1`, the goldens commit on `0c406184`), driving and parked/dimmed, against the scaffold (`## Live bench`).
38. yes: findings and yes/no answers only.
39. yes: V1–V26 below. V1 is yes this round (frozen at 13:08 UTC), so line 39 no longer stands against a V1 no (Q-L39). Each no is reported.
40. The six-lead panel is run by Orchestrator · Abstract from its own session after it gates R1–R12. Its answers go into `## Review panel (v18e …)`.
**E. Visual quality bar and reuse**
41. no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late (as before).
42. AHP1 no (late). AHP2 yes: the blind reader called the dash a driver's display centred on the rev counter and named no maker; that is the test AHP2 asks (R2, Q-L42). The rest yes.
43. OOP1–OOP8, OOP10 and OOP11 yes. OOP9: the parked and dimmed CPU is in `## Live bench`; the parked GPU number is NOT ASSESSED (request 7).
44. DGM1–DGM15:
    - DGM2 no: static labels under the blur gate (request 1).
    - DGM7: the WCAG count is yes; the faster-than-3 Hz area check over 0–59 is no (worst field 28215 px², down from 39988 at v17g).
    - DGM13 yes: lavapipe goldens.
    - DGM14 no: the OSD close can replay a gear change (request 9).
    - The rest yes.

**Rev limiter (RL1–RL22)**
- RL1–RL9, RL11–RL15 and RL18–RL21 yes. RL13: over 30–41 only the 11 lamps flash, at 10 Hz, 3 on and 3 off, tallest 29 px, worst 10° field 3894 of 21526 px².
- RL10 yes: frame 42 is the upshift frame at 8600 rpm (the review key; v17's 8631 was the rpm digits' held value, Q10). On frame 42 the lamps are all lit. Frames 44 and 45 show the count a fresh cluster shows at that rpm (zero release; test `after_a_build_up_the_lamps_the_band_and_the_readouts_return_to_rest`).
- RL16 and RL17: NOT ASSESSED (no render across limiters; no no-shift-cue flag).
- RL22 yes in part.

### Measurements (visual-review, CPU; `review/v18e/`)
- glance, cockpit composites:
  - 01: gear 13.9, speed 7.8, rpm 6.9:1.
  - 02: gear 17.9, speed 7.8, rpm 6.8:1.
  - 03: gear 17.9, speed 5.0, rpm 5.1, lamp 5.8, top lamp (26 px) 5.2:1.
  - 04: gear 17.7, speed 5.5, rpm 4.6, lamp 5.6, band head 3.5:1.
  - Unlit lamps (01, 02) are 2.3–2.4:1; they carry no information.
- static, four states: no area over the cap. The largest are the crown and lenses (5159 px, p95 0.190, max 0.244), the legend row and the scale.
- static, sequence frames 10, 29, 45 and 59: two areas over the cap, each named.
  - Area 7 (4 px at 1809,1612) and area 8 (4 px at 2063,1633) are the 2×3 px scale ticks either side of the crown, p95 0.207.
  - The tick ink is capped at 0.19 (`static_ink`). The band's glow spills about 0.017 onto them while the band is lit past them (`review/v18e/tick_area7_x5.png`).
  - This is a live glow over a static tick, not a static part over the cap. Reported.
- stretch: 0 px not off outside the envelope plus 40 px.
- flash 30–41: yes. 11 lamp areas at 10 Hz (3 on / 3 off), tallest 29 px, worst field 3894 of 21526 px².
- flash 0–59: the WCAG count is yes (worst field 9261 px²). The faster-than-3 Hz area check is no (worst field 28215 px², tallest 293 px): the dish's moving contours during the scripted pull (DGM7, reported).
- motion: idle frames 6–9 still; 0 stalls, 0 spikes.
- cvd 03 and 04: the stages read by count and brightness.
- before diff (`_before` against v18e 02): mean dE 11.60.
- Metal scan, all 64 frames: 0 px over 0.9 inside R 185 outside the gear; peak 0.409.

### Frozen inventory against the render
1. V-1 unlit lenses: yes. The interior median is #131313 (02, the top lens, 14 px box at 1913,1530), against the cap of #1A1A1A. One glint of about 3 px on the key side, no X, and a thin rim from the plate (`review/v18e/lens_top02_x6.png`).
2. V-1 lit lenses: yes. In 03 the lit core shows its key glint and the rim highlight at 1:1 (`review/v18e/lens_top03_x6.png`).
3. V-2 opal: no; reported. The band head is 3.5:1 over its channel (04), but at full frame the channel reads as a dark smoked track, not milky glass (`review/v18e/channel02_1x.png`). The channel is smoked to 0.6 so the band head leads it (fix round 7, the rank fix). A lighter opal would cost that contrast.
4. V-3 right window: yes. On the plate the right window carries its own sweep (key 0: p5 0.033, p95 0.092; key 2: 0.024–0.087), against a spread of at least 0.02 (`review/v18e/plate_rwin.png`). In the render both windows are piano black under the window smoke.
5. V-4 lip: yes, with two areas named. No lip area is over the cap: the v17g lip area of 967 px at 0.238 is gone. The two 4 px areas are the ticks above (named).
6. V-5 cells: yes. No glint matrix on frame 14, or on any frame: the metal's peak is 0.409. The hex outline stays the research's 5° facet (reported).
7. V-6 still zone: yes. No closed ring or fragment on frames 12 and 14 (`review/v18e/dish12_x2.png`, `dish14_x2.png`). The cold reviewer still sees a ragged edge on A.png (02), where the veil fades over part-formed cells (reported below).
8. Lamps: yes. Frames 44 and 45 match a fresh cluster (test above), and at rest the strip is dark (01).
9. Shift: yes. The test `the_shift_holds_until_the_rpm_falls_the_hysteresis_under_the_shift_point` covers it.
10. rpm digits: yes. The 30–41 flash map lists only the 11 lamps. The test `the_rpm_digits_hold_through_the_held_shift_wobble` covers the hold.

**TJX's rejection patterns:**
- (a) The Faraday-wave photograph: the dish shows the squares (frame 14), the hexagons (02) and the twelve-fold rings of the pulls (frames 24 and 50, `review/v18e/dish24_x2.png`, `dish50_x2.png`) as contour photographs lit by a ring. The reader matched the hexagon cells to R1 (a) and R3 Fig. 6.
- (b) No faint texture that shows only at 2x. The brushed necks and crown read at 1:1; the opal etch does not (V-2).
- (c) Not one slab: the dish, crown, pods and logo are separate on black. The reader saw the crown as "a separate bolted-on part", which is the part split the design asks for.
- (d) Not flat widgets: the pods are bevelled with brushed bezels. The reader still calls the pills "plain rounded rectangles", reported.
- (e) Smoked glass, not frosted: the lens and window crops show black smoke with one glint or sweep.

### Cold reviewer (once on the final build, packet `mockups/blind/1816/`, logo zone 280,154,320,56 masked)
- First noticed: the "4", then the arc and the hexagon disc, then the pills. It read the display as a driver's display centred on the rev counter.
- Recognition: "don't know".
- Blind read:
  - gear right 8/8;
  - speed within 1 mph 8/8;
  - lights as each frame shows them 8/8 (frame 38 is the strobe's off phase, read as dark with the ring red);
  - rpm zone 7/8: glance_05 (frame 22, 6812 rpm, 78% of the 8700 limiter) was read as high. The reader took the limiter as about 8,500 from the scale's red mark.
- References: different both ways, for R1, R2 and R3. The hexagon cells of R1 (a) and R3 are the shared feature, and the pages are not a car display.
- Findings, each marked fixed, reported or a departure:
  - No "7": a departure (§6 item 20).
  - The amber and red are short pieces with gaps; no continuous redline: a departure (the arc is cut at the necks, departure 20).
  - Unlit lamps look like "dark bolt heads on a grey brushed strip": not fixed. The lenses now meet the frozen V-1 tolerances (smoked, one glint, a rim), and the reader still reads them as bolt heads. Reported for the panel.
  - The crown sits close to the 3–6 numerals: as at v17 (8 px from each lamp).
  - A ragged edge to the hexagon cells round the black behind the "4": in part. The veil turned the v18c ring and fragments into a fade, but cells are cut where the fade crosses them. Reported.
  - RPM and MPH labels dim grey: request 1.
  - Plain pills on flat grey bars: reported. They are bevelled and brushed (v17).
  - "0" and "×1000" small and grey: request 1.
  - glance_06 dark lamps at the limiter: the strobe's off phase (RL13).
  - The twelve-fold rings read as "a busy scatter of overlapping rings, like bubbles" round the gear: the pattern is the research's twelve-fold quasi-pattern (§2). Reported.
  - Scale numerals unreadable at glance size: request 1.
  - Where the blue fill ends is hard to see: the digits carry the number.
  - Red strength on an OLED: "don't know"; no action.

### Checklist (V1–V26)
- V1 yes: frozen at 13:08 UTC before any v18 render.
- V2 no, and it cannot be fixed afterwards: the 02 composite, its mirror and its luminance view were looked at first (`review/v18c/cold_02.png`, `cold_mirror.png`, `cvd02/`), and each rejection pattern was checked on the crops named above. But the thread that built the dash knows the notes, so the look was not cold. The cold reviewer stands in for it (V3).
- V3 yes: one cold reviewer on the final build, once. The v18d run is kept as the record.
- V4 yes: the gear was noticed first.
- V5 no: the rpm zone was right on 7 of 8 frames (glance_05, at 78% against the 80% line). Gear, speed and lights were right on 8 of 8. This cannot be fixed afterwards (rule 2).
- V6 yes: all values above.
- V7 yes: the squint view separates rest, build-up, shift and strobe.
- V8 yes: gear cap 116, speed 60, rpm 44, numerals 20.
- V9 yes: no digit flashes over 30–41.
- V10 yes: the fade order holds (22).
- V11 yes with two areas named: the 4 px ticks at 0.207 (band glow over a capped tick).
- V12 yes: cvd.
- V13 no: the reviewer named no display. The benchmark is a laboratory photograph, not a display.
- V14 yes: the frozen inventory above.
- V15 yes: the dish's hexagon and square states against R1 Fig. 1a. The reader's coarse answers are "different" for the layout, with the hexagon field shared. The v18 coarse sheet is `review/v18e/reference_coarse_sheet.png` (R1 beside 02 and frame 14, blur 4; R-V15).
- V16 no: the board is a v16 render with v17 markup and the v18 notes, not a v18 board render (R-V16, reported).
- V17 yes: the plate's materials can be named at full frame, except the opal (V-2).
- V18 yes.
- V19 NOT ASSESSED: the dish is liquid metal, not glass. The lenses and windows are smoked dielectric, checked under 27.
- V20 yes.
- V21 yes: motion.
- V22 yes: 30–41.
- V23 yes: gear change.
- V24 yes.
- V25 yes: the before diff, mean dE 11.60.
- V26 yes: the new goldens against the v17g goldens, mean dE 0.41 / 1.18 / 1.06 / 1.53 for 01 to 04 (`review/v18e/golden_diff/`). The changes are this round's: the lenses, the veil and the key light off.

### Record items of the v17g panel
- Fixed in this round:
  - The panel gate reading old headings (retitled; S1, Q1).
  - The OSD comments (S2, Q7).
  - Reduced flash mid-flip (S3).
  - The cold reviewer on the final build (R3, Q5).
  - The render tied to the commit (Q4).
  - The 01 GPU (Q-L5).
  - Line 39 against V1 (Q-L39).
  - TASK and HISTORY (T-L33, S11).
  - `opal_patch_00002_` (T7).
  - The ledger's p95 (T8).
  - RL10's frame 42 (Q10).
  - The golden log's head line (Q11: `goldens18.head`).
  - The shader path in "Shared places touched" (checker C2).
  - R7, R8.
  - "As on main": the v17 line 19 run was on the branch, as the line now says in this round's 19.
- Reported:
  - S-L2: the packet's cylinder count (an offset not yet checked against the real game, AGENTS rule 1) still sets the wavenumber when it is non-zero; the OSD setting is the fallback;
  - `RESUME_DT` (S4: the test uses the constant, not a pinned value);
  - the kit's CPU mirror does not clamp `soft` (S5, shared kit code, request 16);
  - a test restates constants (S14);
  - R6 (planned test names: three exist exactly, two under near names);
  - R9 (the Fig. 1 caption quote, left as the record of what was read);
  - S12 ("seamless tileable" stays in the prompt until the next etch regeneration);
  - S13 and KPR7;
  - the parked GPU (Q8, request 7);
  - U6 (hood unit 16.3 px; the dash is cockpit only);
  - U7 (the right pod at the scrim feather).

### What the review set could not show
- The parked GPU time (request 7).
- Limiters other than 8,700 rpm (RL16).
- The hood view (the dash is cockpit only).

## Gate round 1 fixes (v19, code `eb0fbee2`)
Orchestrator · Abstract's gate on `9556b168` was GATE NO with six items (`D:\FH6\orchestrators\orch-abstract\reviews\faraday_mandala.md`, R2 to R8). The fixes are in three commits on top of the v18e closing review, and the final build is v19c (`eb0fbee2`). It was rendered on the RTX 3070 Ti under gpu-lock (local lane, merge priority) from a clean tree (`head eb0fbee2 changed 0`). Evidence is in `mockups/FaradayMandala/review/v19/` and `mockups/max-rpm-4500/`, `mockups/max-rpm-12000/`.

**What changed, in order:**
- v19 (`899b95d0`):
  - The rpm's wavenumber slews (`CREST_RATE_HZ` 2.5): no crest passes a point of the metal faster than 2.5 a second (DGM7).
  - The opal channel is milky: smoke 0.6 → 0.45, an additive milk ring at luminance 0.045 under the band, a 9° scatter of light past the band head at 0.15, and the band's light at 0.45 (from 0.32) (V-2).
  - The printed units (MPH, KM/H, RPM) at cap 26 (from 24), with a synthetic weight of 0.6; the ticks at 0.16 (DGM2).
  - preview-export renders the parked, idle-dimmed frame and prints its GPU time (OOP9, request 7).
- v19b (`c3fe4ad1`): the wavenumber snaps at the shift point. The slew had left rim pixels flickering through the limiter hold (frames 30 to 41); now the surface stands still there and only the lamps strobe (RL13).
- v19c (`eb0fbee2`): the print ink at 0.195 (from 0.20; the v19 static check had four areas at p95 0.201), the scale legend at cap 22 and weight 0.8, and the numerals at the print weight, so the legend no longer outweighs the 0 (DGM2).
- A new unit test, `a_pull_moves_no_crest_past_the_rim_faster_than_the_crest_rate`, checks the slew on a pull and the lock at the shift point.

| Gate line | Item | Answer at v19c | Evidence |
|---|---|---|---|
| R2, R3 | V-2: the opal reads as milky glass, with the band head at least 3:1 | yes. The unlit channel is a lighter, milky grey band instead of the dark smoked track, and light scatters into it past the head. The head against its channel reads 5.2:1 in 02, 3.5:1 in 03 (the band at its shift share) and 4.4:1 in 04 | `review/v19/channel_cockpit_1x.png` (v18e against v19 at 1:1); glance zone `head02:78,-228,34,30` on each `*_cockpit.png`, `review/v19/g_band_*` |
| R4 | OOP9: the parked and dimmed GPU time is 0.5 ms or less | yes: 0.275 ms, 14 draws (the 01_idle state at 900 rpm, settled, under the app's dim at the floor of 0.35, bloom off) | preview-export at `eb0fbee2`: `parked_dimmed 0.275 ms GPU`; `parked_dimmed.png` |
| R5 | DGM2: the static labels are at least 2.5:1 at a static level of 0.20 or less | yes. Glance in all four states: legend 3.0:1, MPH 2.8 to 3.2:1, RPM 2.8 to 2.9:1. Static over the four states: every area at p95 0.194 or less, "static structure stays at or below 0.2 (p95): yes" | `review/v19/glance_<state>/`, `review/v19/static/` |
| R5 | DGM7: the faster-than-3 Hz area is within the limit | yes: worst field 15065 px² of 21526 over frames 0 to 59 (28215 at v18e). Over frames 30 to 41: worst field 3894 px², tallest 29 px, both yes | `review/v19/flash/`, `review/v19/flash3041/` |
| R7 | RL16: numerals, ticks and stage marks keep their places and read at a low- and a high-revving limiter | yes. At 4,500 rpm the scale reads 0 to 4, at 12,000 rpm 0 to 12; the numerals stay on their radius, evenly spaced, the stage marks (amber, red) keep their share of the band, the lamps and band light the same way, and the sequence GPU p50 is 0.270 and 0.269 ms | `review/v19/rl16_02_mid_cruise.png`, `rl16_03_redline_strobe.png` |
| R7 | RL17: no shift cue in top gear or on an EV | NOT ASSESSED: `Signals` on this branch carries no top-gear or EV flag, so the dash cannot tell those cases apart. This is a host request (shared `Signals`), not a dash change | — |
| R8 | Line 30: the v18d and v18e notes on the Penpot board | yes: appended to the notes text (`fb841ab2-9a5e-8070-8009-120737f71c3e`, page `65dba100-933b-8017-8009-03d1c9ad1b9b`) at about 16:25 UTC, before the v19 code, with the round-9 plan (opal, labels, flash slew, RL16 renders) | Penpot page "07 · FaradayMandala" |

**What stays reported, not fixed:**
- **The strip-height line over the whole second (frames 0 to 59) is no: the tallest flashing area is 129 px (196 px at v19, 293 px at v18e).** The area check and the WCAG count check are yes, and over the limiter hold both lines are yes. What remains is 1- and 2-frame sparkle on the dish's contours during the pulls, at 12 to 15 Hz. The contours draw about three lines per wavelength, so a crest moving at 2.5 Hz still turns a pixel on and off several times a second. A slower slew would make the pattern lag the rpm by more than a second.
- **The static check over the sequence frames (10, 29, 45 and 59) marks three areas over the cap.** Area 1 (854×453 at p95 0.211) is the lit band and the dish in the pulls, and areas 2 and 3 (p95 0.927) are where the "3" and "4" gear glyphs overlap. These are live data that happen to be the same in those four frames, not static structure. The static check over the four states is yes.
- **The band zone at the fixed position `band:222,-56` is no in 01, 02 and 03.** It sits on the head only in 04 (3.5:1). The head itself is measured above.

**Other checks at v19c:**
- Motion: idle frames 6 to 9 are still, with no stall in the pulls.
- The cvd panels still read.
- Stretch: 0 px outside the envelope.
- GPU per state: 01 to 04 at 0.240, 0.263, 0.273 and 0.345 ms; held shift and limiter at 0.272 ms; sequence p50 0.269 ms, p99 0.276 ms. One render at 16:4x UTC printed 12 to 15 ms for every state while the card sat at a lower clock. The rerun a minute later gave the numbers above.
- Goldens on WSL lavapipe at `eb0fbee2` (`59837a9a`): written, checked twice with no `.actual` file, and rewritten byte-identical. Mean dE against the v18e goldens is 0.65, 0.82, 0.73 and 0.71. The all-dash image check fails only `ValkyrieLmp1`, as `main` does (request 12). Its `.actual` files are in `D:\FH6\dashes\faraday_mandala\review\close19\valkyrie_red\`.
- Workspace gate at `59837a9a`: check and clippy (`-D warnings`) exit 0. Tests: 49 suites with 1595 tests pass, and only `review_panel_gate` fails, as it must until the panel. `dash_gates`: 14 passed. fmt flagged the import order in preview-export, and `3225a5a1` fixed it; `fmt --check` then exits 0. Logs are `close19\wsgate19.log` and `wstest19.log`.
- Live bench at `3225a5a1` (the app built at `59837a9a`; the commit after it only reorders preview-export's imports). It ran at about 17:02 UTC on the RTX 3070 Ti, under the local lane, against the scaffold AbyssalShearBloom:

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|
| FaradayMandala, `bmw_m4_cs` | 5623 | 7.0 / 15.0 | 0.652 / 0.971 | 0.710 / 3.021 |
| Scaffold, `bmw_m4_cs` | 5600 | 3.0 / 11.0 | 0.613 / 0.929 | 0.668 / 2.621 |
| FaradayMandala, `parked` | 3483 | 7.0 / 15.5 | 0.669 / 0.977 (dimmed 0.670 / 0.965) | 0.716 / 1.026 |
| Scaffold, `parked` | 5109 | 2.5 / 7.4 | 0.569 / 0.893 (dimmed 0.531 / 0.816) | 0.613 / 2.496 |

  The dash's own share (p50, the dash minus the scaffold) is 0.039 ms driving, 0.100 ms parked and 0.139 ms on dimmed frames, each under 0.3 ms. The host was quieter than at v18e (scaffold p50 0.613 against 0.864), and every p99 is now under 1 ms. Reports are in `close19\live_bench_*.md`.


## History: review panel (re-panel on `f58ac408`, 2026-12-15 17:09–17:34 UTC; fixed in round 10)

Run by Orchestrator · Abstract on `f58ac408` (code `eb0fbee2`, v19c), six seats in parallel, then the checker. Full answers: `D:\FH6\dashes\faraday_mandala\review\PANEL.md` and `review\panel_r2\` (`seat1_director.md` … `seat6_qa.md`, `checker.md`). Result: **not ready to merge**. Round 10 (plate v19 and v19b, code v20) answers it below. A new look for the dish is a new review point, so a new panel follows the next gate; this panel is not re-run.

| # | Seat | Agent | Lines answered no |
|---|---|---|---|
| 1 | Design director (hat 3C) | `hmi-design-director` | 27, 28, 42, 43; V15–V18; AHP1, AHP2, AHP4; TV1, TV4, TV6 |
| 2 | HMI/UX | `hmi-ux-lead` | 22, 43, 44; V5, V6, V7, V11, V12; OOP5; DGM2, DGM3, DGM14; TV6 |
| 3 | Research scout | `research-scout-lead` | 42, 44; V13–V16; AHP1, AHP2; DGM10; TV6 |
| 4 | Technical artist | `tech-artist-lead` | 27, 30, 32, 33, 41; V17, V18; KPR4, KPR7; AHP12; TV1, TV2, TV6 |
| 5 | Rust systems and graphics | `rust-systems-lead` | 2, 7, 41, 43, 44; KPR2, KPR3, KPR5, KPR7; DGM7, DGM14, DGM15; TV1; NOT ASSESSED 5, OOP9 |
| 6 | QA | `qa-release-lead` | 37, 39, 41, 42, 43, 44; V24, V26; OOP9; DGM7, DGM9, DGM14; TV6 |
| — | Checker | `review-panel-checker` | 61 grouped findings (G1–G60, C1, C2); G20, G49, G53 and G56 not confirmed; D4 (in G44) not checkable |

**Material gaps (the 12-08 rule: fixed, not reported).** Plate v19 and v19b passed through Tools · Asset check (Check 4 and its re-check; `D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`).
- G11 (`KEY_SHARE` 0, the G-driven specular gone): fixed. A broad key (GGX 0.14, 42°, share 0.16) shades each wave's key-facing flank and swings with lateral G, and a meniscus crescent round the rim on the key's side (0.17) carries the specular at idle (`mod.rs`, departure 28).
- G12 (hex-nut cells): fixed. The key models the flanks as relief and leaves flat metal a black mirror; a quarter of the twelve-fold set under the hexagons (`QUASI` 0.25) varies the cells across the dish (departure 27).
- G13 and G33 (grey opal, code-only fix): fixed in the plate. A cooler, lighter body (0.055, 0.060, 0.072), SSS 0.9, coat 0.6, under the new etch; the code's milk ring is gone. Asset check: opal v3 yes (band median 0.050–0.051).
- G14 (ball-bearing lamps): fixed in the plate. Flat smoked faces with no clear coat in chamfered black chrome bezels: body 0.012–0.013 against the crown's 0.033–0.052, one thin rim catch (0.20–0.22) that moves with the key (`close20\plate19b_probe.log`); the code's lens smoke and unlit glint are gone.
- G15 and G16 (grey windows painted black; a flat swing window): fixed in the plate. Anti-reflection black glass (spec 0.06, no coat) with two fixed window strips, so every key carries one soft band; the hero sky moved off the mirror direction, which had greyed every gloss face. Rest windows #0D0D0F to #2E2E30, spread 0.04–0.05 in the rest and swing states (`close20\probe20d.log`); the code's window smoke is gone. Asset check: windows yes.
- G17 (etch invisible, grain amplified): fixed. A new sandblasted-opal prompt (seed 73527), a tighter neutral spread (0.05) and a larger tile; Asset check: etch v3 yes.
- G18 (neck joint): fixed. The joint is an annular sector on the channel's wall (test: every point between R 240 and 243).

**House rules and signature.**
- G1 (lip catch line p95 0.248): fixed. The lip strip at 0.016 and the plate's highlights rolled off under 0.35 (`img::cap_highlights`); static over the four states p95 0.194 and the lip area 0.194 at v20d (`close20\measure20d.log`).
- G2 (shift and limiter one still, RL4): fixed. The limiter cuts the forcing and the metal lies flat, a black mirror held 0.4 s past the last limiter frame (departure 26; test `the_limiter_cuts_the_waves_to_a_flat_mirror_and_they_return_after_it`).
- G3 (slew snap at frame 27, unrecorded): fixed. No snap; the slew and the 4 Hz crest rate are departure 25, and `spec.md`, RESEARCH §9 and the checklist lines are updated.
- G4 (flash 0–59, DGM7 contradiction): area and WCAG count yes; the strip-height line stays no at 115 px (129 at v19c): the band head and contour pixels during the pulls, counted in `close20\flash0059_20d.log`. Reduced flash now halves the slew (`K_SLEW` × 0.5; test). Reported, one statement only, in the closing review below.
- G19 (labels under 4.5:1): explained. Update 11 ruling 1 sets 2.5:1 for printed text at 0.20 static or less; the labels measure 3.0–3.1:1 (`close20\measure20d.log`).
- TV1, TV2, TV4: answered by G11–G17 and G3. TV6 and G35 (a capsule–disc–capsule silhouette that echoes a current production layout): a layout call, routed to Lead · Design and TJX's review; not changed in round 10.

**Code and records.**
- G23 (gear-10 entry): fixed; the test now asserts the entry's 1.12 scale and slide against the still zone (R 94).
- G24 (`NumCylinders` unverified): fixed in the dash. The user's setting wins and the packet is the fallback (`physics.rs`; RESEARCH §7; README).
- G25 (no-assets fallback over the static cap): fixed; no-assets static p95 0.149 (`close20\static_noassets20d.log`).
- G26 (stale docs) and G52 (recipe comments that contradict): fixed.
- G36 (family spec): fixed; `fluid-generative.md` has a FaradayMandala row with departures 12, 13 and 26.
- G46 (rotary): RESEARCH §10 and README now say a rotary's owner enters twice the rotor count; the pre-flight test covers a two-rotor.
- G47 (λ correction): added to request 5.
- C1 (EV Hz line): departure 11 corrected to what the code draws.
- G5, G8, G57, G58 and C2 (evidence): every number in the closing review below comes from a saved log in `D:\FH6\dashes\faraday_mandala\review\close20\`; the goldens are written before their diffs; the bench reports carry the dash's and the scaffold's names; logs are kept whole.
- G6, G7, G9: `render_head` and the masters list updated to v19b; preview-export's lines (request 7) and asset-forge's `img.rs`, `hero/rig.rs` and `hero/mod.rs` are under "Shared places touched".

**Reported (owner outside the dash, or late and unfixable).**
- G22 and DGM14: the OSD close replays a gear change (host request 9).
- G28: AHP1, KPR2, KPR3 and line 41 came late; recorded as they were.
- G29: the cold reader's "don't know" and "different" (AHP2, V13, V15) stay as answered (one run per review point).
- G34: KPR4, the private render path (request 11). G41: the hood can be picked (request 14). G39: the colour budget in h1 belongs to that hood state.
- G10: the four unused prebuild files (request 4).
- G27: the necks cover a numeral by design (departure 20).
- G40: the rpm shows to 1 rpm under a 100 rpm hold, as motorsport displays do (Bosch DDU, MoTeC).
- G42: the response line shows only with a user-set count, and the review states use the packet's 0, so no render shows it; the unit test covers it.
- G43: the right pod at the scrim's feather is the host's fit (`fit` model).
- G44: B3, L1 and D4 need web access the panel did not have; G45: L3 against the golden rule is Lead · Design's call; G48: the HyperbolicTiles sibling line gives construction, not glance; G55: `RingLight::soft` is a design model (`docs/specs/optics.md`).
- G59: ValkyrieLmp1 red on `main` (request 12). G60: AHP11 emblem NOT ASSESSED (the brand's 2x logo file is missing on this branch).
- RL17: NOT ASSESSED; `Signals` has no top-gear or EV flag (host).
- G31: B2's lit share against the frozen 20% has no threshold; measured again in the closing review.

## History: closing review (round 11: board r11, plate v22, code v22b `e06a7480`)
Orchestrator · Abstract's ROUND 11 GO (2026-12-16 08:20 UTC) carried Lead · Design's lamp-row ruling A (`D:\FH6\dashes\faraday_mandala\review\close21\LEAD-DESIGN-RULINGS.md`). The lamps go. The shift colour goes on the dish's own band, white-hot at the cut. The limiter is the metal's cut (the flat mirror, as built). Any strobe is a band segment of at most 42 px at the limiter end, white-hot on and dark off, with no saturated red. TJX's words in this chat are unchanged: "Isn't the Rev counter the animation ?" He gave no other answer, so the ruling stands.

**Order of work (board first):**
1. Board r11 (`516d8991-3899-8088-8009-1aba0f0597de`, page `07 · FaradayMandala`): rest, build-up, shift, limiter on and limiter off. Each picture is a v23 render with the crown masked and the band repainted. Exported to `D:\FH6\dashes\faraday_mandala\boards\r11_board.png`; P1 posted and the R0 row sent to Orchestrator · Abstract (08:05).
2. Plate v22 (`945a3550`): the crown, the 11 smoked lenses and their bezels leave the recipe. Recipe tests check that no lamp or crown part remains. Static p95 is 0.040, 0.048 and 0.046, with a max of 0.342. Tools · Asset check: PASS (Check 6: the parts are cleanly removed, and the only other change is the crown's reflection gone from the lip's inner glass). P4 posted.
3. Code v22 (`c610483d`): the lamps, the fallback's crown and their tests are gone. `band_light` gives the band's body and middle per state:
   - build-up: held under the shift colour's own light;
   - shift: the full shift colour;
   - limiter: white-hot, the shift colour 0.75 of the way to the ink.

   `draw_strobe` draws the band's last 9° at the limiter end in white, with no glow (about 38 px tall at most; 27 px measured). New tests cover the strobe's size and colour, RL11, and the strobe's first lit frame.
4. The v22 render's held shift flashed over a quarter of a 10° field in the waves (22,841 px² of 21,526; `review\r11\rm24.log`). v22 had dropped the 0.7 and 0.40 steps of the ring the metal mirrors, which v23 and the board both have. v22b (`e06a7480`) puts them back (`metal_level`, test `the_ring_lends_the_metal_less_light_through_the_cue`).
5. Departure 29 is in RESEARCH §6, `spec.md` and the family spec (`fluid-generative.md`, FaradayMandala rows), in the same commit as the goldens (RL21).

Evidence is in `D:\FH6\dashes\faraday_mandala\review\r11\`:
- `rm24b.log` (render and measurements of v22b), `held_shift_split.log` and `flash_held1271.log`;
- `goldens24.log` and `golden_diff.log`;
- `wstest24_red.log` (the red run on `36a8ee72`), `wsgate25.log` and `wstest25.log`;
- `build22c.log` and `build22d.log`;
- the live bench reports `live_bench_*.md`.

The renders were made from preview-export built at `e06a7480`. The render log's first line says `tree-changes 1`: that is `crates/fh6-gpu/src/context.rs`, the goldens script's temporary Vulkan switch. It ran in parallel, is not compiled into the preview-export binary, and was reverted ("switch reverted: 0 files differ").

### Rev limiter (RL1–RL22, `REV-LIMITER-SPEC.md` §4)
- RL1 yes: the band round the dish is the rev indication. It is the dish's own diffuser, and no row of pods or dots remains (board r11, `p6b_v22b_rl4.png`).
- RL2 yes: the band is the one rev element. Every state reads `at_shift()` and `on_limiter` from Signals on the same frame (tests `the_band_turns_on_the_shift_latch_frame`, `the_limiter_implies_the_shift_at_every_osd_shift_point`).
- RL3 NOT ASSESSED: there is no lens. The lit band is an emission in the opal with a hot middle and a glow.
- RL4 yes: four different pictures (`review\r11\p6b_v22b_rl4.png`):
  - rest: the primary;
  - build-up: the primary, held under the shift colour's light, with the waves at 0.7;
  - shift: the steady shift colour, with the waves at 0.40;
  - limiter: a white-hot band over the flat mirror, with the end segment on and off.
- RL5 yes, once the hold settles. Over held frames 32–41 (at the shift, under the limiter) the motion profile shows 0.00% changed and the flash audit finds no flashing area (`held_shift_split.log`, "flash held 30-41": 0 px). Frames 12–31 are the end of the pull: the wavenumber's slew (4 Hz crests, departure 25) brings the pattern to the shift rpm's. Its contours, in the shift colour, sparkle at 10 to 15 Hz:
  - 13,800 px over frames 12–23, worst field 8,498 px²;
  - 2,260 px over 24–35, worst field 1,842 px².

  The tool counts that orange as red. This is the live wave motion of Lead · Design's ruling (2) ("live motion, not a strobe"), not a shift pulse; the band itself does not flash. Reported.
- RL6, RL7 yes: tests `the_limiter_implies_the_shift_at_every_osd_shift_point` and `the_shift_holds_until_the_rpm_falls_the_hysteresis_under_the_shift_point`. The band shows the limiter look only while the limiter is held (`limiter_held` since v24).
- RL8 yes: the stages read `shift_rpm`, `limiter_rpm` and `on_limiter` from Signals. `STAGES` (11) is only the count of the shared `ShiftLights` steps, not a threshold.
- RL9 yes: the strobe is lit on the first limiter frame (test `the_band_is_steady_at_the_shift_point_and_only_its_end_strobes_on_the_limiter`), and the limiter look starts on held frame 45.
- RL10 yes: the shift and limiter looks end on the upshift (held frames 72–74, sequence frames 42–44). Since v24 the kit ends the look on the gear change (`Signals::limiter_held`; test `an_upshift_ends_the_limiter_look_on_its_frame`).
- RL11 yes:
  - In code, the shift band's body and middle are at least the brightest build-up band's (test `the_shift_band_is_the_brightest_the_band_shows_before_the_limiter`).
  - At the glance, the band top is 3.4:1 at the shift (h1) and 3.5:1 on the limiter (h2), against 3.2:1 at the cruise.
  - The strobe's on-phase is 13.1:1 (h2, `strobe` zone), at or above 4.5:1.
- RL12 yes: the shift turns the whole 270° band (16 px wide, about 5 px at 960×540) and the lit waves orange, and the limiter turns it white with the waves gone flat. That is a large area, not a hue on a thin strip. Not blind-read on this build (the cold reviewer is not rerun this round, rule 2).
- RL13 yes on a 27-frame hold (held frames 45–71, `rm24b.log` "held flash 45-71"):
  - only the strobe flashes: 617 px at 10.0 Hz, 3 on and 3 off;
  - tallest 27 px; worst 10° field 617 of 21,526 px²;
  - red 0 px; no rate between 3 and 6 Hz.

  The one-second count, over held frames 12–71 (one second ending in the hold), is yes: 1,864 px flash more than three times, worst field 1,115 px² (`flash_held1271.log`). Sequence frames 30–41 give the same 617 px at 10 Hz.

  Since v24 the look also holds through a deep bounce (3% to 8%): only the strobe's stretch moves (test `a_deep_limiter_bounce_moves_only_the_strobe`; the flash audit over a bounce is in "Limiter hold").
- RL14 yes, in the driver's limiter style since v24: Breath is the 2 Hz breath, which never goes dark (test `under_reduced_flash_the_limiter_breathes_and_never_goes_dark`), and Steady stays lit without a change (test `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`; `dash_gates`' steady gate). A bounce gives neither a dark phase (`a_deep_bounce_cannot_flash_the_breath_or_the_steady_light`).
- RL15, RL16 yes: renders at 4,500 and 12,000 rpm limiters (`mockups/max-rpm-4500/`, `max-rpm-12000/`, sequence p50 0.265 ms). The red mark runs from `shift_rpm` to the car's limiter (`limiter_rpm` since v23, car-aware revs; see "Car-aware revs adopted").
- RL17 yes since v23 (car-aware revs): `Signals::no_shift_cue` (top gear, or a car whose profile has no shift cue) gives no stage, no stage mark and no shift colour, while the limiter still turns the band white-hot and strobes its end (test `with_no_shift_cue_the_band_never_takes_the_shift_yet_the_limiter_strobes`). EVs are flagged through the profile until the packet's EV check (check C).
- RL18 yes since gate round 11 (v22d): the band at rest and in the cruise is at 0.45 of the band light at most. On v22b this line quoted a `probe` of the amber mark in state 01 alone (0.189), while `static` over the four states marked it over the cap (area 1, p95 0.205): that was a no. The mark is now under `TICK_LUMA`, and `static` over the four states marks no area over the cap (`rm28.log`; see "Gate round 11 fixes").
- RL19 yes: the cvd panels of 03 and 04 read. Shift and limiter differ by brightness (white-hot at 0.7 against the shift colour's 0.29 luminance), by the flat metal, and by the end strobe.
- RL20 yes: the gear's `cue.held()` pulse is unchanged, and the band wraps the gear.
- RL21 yes: departure 29 in RESEARCH, `spec.md` and the family spec, with TJX's words and Lead · Design's ruling.
- RL22 yes: `h1_shift_held`, `h2_limiter_held`, `held_sequence/` and the 4,500 and 12,000 rpm sets are present.

### Checklist (`CLUSTER_PROMPT.md` lines 1–44), on v22b
**A. Hard rules**
1. yes: no button mask in the module.
2. yes: every input is live telemetry or a setting.
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` in the module's non-test code. The new helpers are plain arithmetic.
4. yes: `warm_frames_do_not_allocate` passes in `dash_gates` (line 13).
5. yes, GPU from preview-export at `e06a7480` (`rm24b.log`):
   - 01–04: 0.236, 0.258, 0.254 and 0.340 ms;
   - held shift 0.265 ms, held limiter 0.253 ms;
   - parked and dimmed 0.273 ms;
   - sequence p50 0.266 ms, p99 0.269 ms.

   Every value is under 0.5 ms.
6. yes, on the share the rule names (CPU per frame p50, the dash minus the scaffold AbyssalShearBloom, at `74266e44`, `live_bench_*.md`): 0.098 ms driving (1.288 − 1.190) and 0.160 ms parked (1.320 − 1.160). On the idle-dimmed frames alone the difference is 0.365 ms (1.399 against 1.034; 656 dimmed frames against 1,244), over 0.3 ms: reported, not fixed. The host was busy during this bench (the scaffold's p50 was 1.190 ms against 0.613 at v19c, whose shares were 0.039, 0.100 and 0.139 ms). The dimmed path's only new work this round is a level choice (`metal_level`). The bench was run once and not repeated.
7. yes: rpm, speed and gear reach the screen in the frame, and the band and strobe change on the data's frame.
8. yes: the dash draws only when the host calls it.
9. yes: no non-Rust source.
10. yes: every commit by `TJX <TJX@Ngage.com>`, with no trailer; no real name, personal path or email.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes, on `74266e44` (`wsgate25.log`, `wstest25.log`): fmt, check, clippy `-D warnings`, the workspace test (every test binary ok, 0 failed) and `dash_gates` (14 passed). The first run on `36a8ee72` was red in one asset-forge recipe test, which still counted the removed crown (13 parts, not 14; `wstest24_red.log`). It was fixed in `74266e44`, and the gate ran again in full.

**B. Rendering laws**
14. yes: premultiplied linear. The strobe and the band are additive light over the channel.
15. yes: the strobe's sweep is clamped to the arc (`deg(STROBE_DEG).min(arc_sweep)`), the band body to the arc minus the strobe, and G5 passes in `dash_gates`.
16. yes: the plate lookup has a procedural fallback. The no-assets set renders (sequence p50 0.219 ms, `rm24b.log`, "== no-assets").
17. yes: MSDF text, `TabularSpeed`, and the user's font.
18. yes: `stretch` finds 0 px outside the envelope plus 40 px.
19. yes: goldens on WSL lavapipe at `e06a7480` (`goldens24.head`): written, checked twice with 0 actual files, and rewritten byte-identical (`goldens24.log`). The all-dash run fails only `ValkyrieLmp1`, as `main` does (request 12); its actual files are in `review\r11\valkyrie_red\`.
20. yes: palette roles and tokens. White-hot is the palette's shift colour moved towards the palette's ink.
21. yes: the metal and ring are as before (`optics.md` §7, the soft edge marked a design model).

**C. Design**
22. yes: the gear leads at 13.9–17.9:1. At the shift and on the limiter the band (bandTop 3.4–3.5:1, strobe 13.1:1 on) leads the waves, which are at 0.40 of the ring's light. Then come the speed (5.3–8.5:1) and the rpm (5.1–7.1:1).
23. yes:
    - gear 13.9–17.9:1, speed 5.3–8.5:1, rpm 5.1–7.1:1;
    - band head over its channel 5.1:1 (02), 5.7:1 (03) and 3.7:1 (04);
    - strobe on 13.1:1.
    - Labels are at 3.0–3.1:1 (Update 11 ruling 1, 2.5:1).
    - The `band:222,-56` fixed box and the `strobe` box off the limiter sit on unlit channel and carry nothing, as before.
24. yes: round (1920, 1835) inside the envelope; cockpit only.
25. yes: RESEARCH names the benchmark and departures 1–29.
26. yes: the dish, pods and logo are separate on black, joined by the necks. There is no crown.
27. yes: plate v22 (Asset check Check 6). The pods, the windows, the necks, the lip and the milky opal channel are unchanged from v19b (Check 5).
28. yes:
    - Only the band's end segment strobes, 3 on and 3 off at 10 Hz.
    - The shift is steady once the pull has settled (RL5).
    - The gear change has no blank or doubled frame (motion).
29. yes: palette roles, the user's font and the logo zone come from the frame input.

**D. Workflow and assets**
30. yes: the board came first. Board r11 and its P1 post were made before the plate and the code. v22b puts the board's metal levels back, so it matches the board rather than changing it.
31. yes: Penpot page `07 · FaradayMandala` holds board r11, `516d8991-3899-8088-8009-1aba0f0597de` (`README.md`).
32. yes: Blender plate v22 (recipe `faraday_mandala::hardware_scene` at `945a3550`). The ComfyUI etch is unchanged (seed 73527).
33. yes: Tools · Asset check passed plate v22 (Check 6, `D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`).
34. yes: every render, plate, golden, gate and bench ran through gpu-lock (local and build lanes, merge priority), on the PC's card or on WSL lavapipe.
35. yes: TJX's only words this round are quoted above, and the ruling is Lead · Design's.
36. yes: `mockups/FaradayMandala/index.html` from preview-export at `e06a7480`.
37. yes: 60 s with `mock-udp` streaming `bmw_m4_cs` and `parked`, exit 0 (`bench25.log`). Driving: 4,702 frames (78.4 fps); receive to `present` p50 1.328 ms, p99 2.885 ms; CPU per frame p50 1.288 ms, p99 1.782 ms. Parked: 3,424 frames; CPU per frame p50 1.320 ms, p99 1.779 ms. The 60-frame sequence: digits held by hysteresis, no stall, idle still (`rm24b.log`, motion).
38. yes: findings and yes/no answers only.
39. yes: V1–V26 below; each no is reported.
40. The six-lead panel is run by Orchestrator · Abstract after its gate. A new panel follows on this build.

**E. Visual quality bar and reuse**
41. no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late (as before).
42. AHP1 no (late). AHP2 as at v18e (the cold reviewer is not rerun). The rest yes.
43. OOP1–OOP11 yes. OOP9: parked and dimmed GPU 0.273 ms; CPU on line 6.
44. DGM1–DGM15:
    - DGM2 yes under Update 11 ruling 1 (labels 3.0–3.1:1 at static ≤ 0.20).
    - DGM7: over 0–59 the area check is yes (worst field 14,776 of 21,526 px², `rm24b.log`) and the WCAG count is yes (3,669 px²). The strip-height line stays no (156 px: the dish's contours and the counting digits, ruled live motion in Lead · Design's ruling (2)).
    - DGM14 no: the OSD close can replay a gear change (request 9).
    - The rest yes.

### Checklist (V1–V26), on v22b
- V1 no, and it cannot be fixed afterwards: the round-11 expectations are the ruling and the board, written before the code. They were not frozen as a separate list before the v22 render opened.
- V2 no (as at v18e): the builder's look is not cold.
- V3, V4, V5, V13: answered once at v18e and not asked again this round (rule 2). The cold reviewer of round 10 (`blind2115`) read the lamps as a separate row of dots; this round removes them.
- V6 yes: the glance values above, all four states plus h1 and h2.
- V7 yes: the squint views separate rest, build-up, shift and limiter (`review/r11b/glance_*/`).
- V8 yes: gear cap 116, speed 60, rpm 44, numerals 20; the strobe is 9° of the 16 px band.
- V9 yes: no digit flashes over held 45–71 or sequence 30–41.
- V10 yes: the fade order holds (line 22).
- V11 yes, with two areas named (`rm24b.log`, "static"):
  - Area 1 (487 px at 2138,1712, p95 0.205) is the amber stage mark. In 01 it is 0.189 (probe); the band's glow lifts it in the lit states. This is the v18e tick case, live glow over a capped mark.
  - Area 2 (370 px at 1962,1632, p95 0.234, max 0.265) is the plate's lip catch line. The lip is dimmer than on plate v19b (probe of 2080,1640 60x60 in 01: max 0.254, against 0.332 in the v19c render). In the round-10 renders that region also held the lit lamps (max 1.0), so it was not static there.

  Reported to the gate as the passed plate's lip, not a new part (G1's lip area is now measured on its own).
- V12 yes: cvd 03 and 04.
- V14 yes: board r11's five pictures against the v22b frames (`p6b_v22b_rl4.png`).
- V15 as at v18e.
- V16 yes: board r11 is the round's board, and v22b matches it (zones, colours and metal levels).
- V17, V18 yes: the plate's materials as at v19b, minus the crown.
- V19 NOT ASSESSED: no glass instrument (liquid metal and smoked dielectric).
- V20 yes: 0 px outside the envelope.
- V21 yes: motion, idle frames 6–9 still, 0 stalls.
- V22 yes: 30–41, and held 45–71.
- V23 yes: the gear change.
- V24 yes.
- V25 yes: the before diff, mean dE 11.23.
- V26 yes: the new goldens against the round-10 goldens, mean dE 0.79, 0.79, 1.93 and 1.16 for 01 to 04 (`golden_diff.log`). The changes are this round's: the crown gone from the plate, and the band and strobe in 03.

### The f58ac408 checker's confirmed items, after round 11
Round 10 answered each one in `## Review panel (re-panel on f58ac408 …)`. Round 11 changes the following:
- G14 (ball-bearing lamps): void. The lamps and lenses are gone (ruling A).
- TV6 and G35 (the layout): Lead · Design ruled the lamp row (A). The capsule–disc–capsule silhouette is unchanged and stays with Lead · Design.
- G1 (the lip): the lip's catch line now measures on its own at p95 0.234 (V11 above), and is reported to the gate.
- G2 (RL4): yes, with four states on the band (RL4 above).
- G4 and DGM7: the area check and the count are yes on 0–59; the strip height stays no, as ruled.
- Every other confirmed item stands as round 10 recorded it.

### What the review set could not show
- A blind read of this build (V3–V5 and V13 are not rerun, rule 2). The panel sees the new build.
- RL17 on a car of its own: since v23 `Signals::no_shift_cue` carries it and a test shows it, but preview-export renders no top-gear or EV state.

## Gate round 11 fixes (v22c, v22d and v22e, plate v22b; final code `1a07ab67`)
Orchestrator · Abstract's gate on `b4e2c496` said NO, with four findings, GF1 to GF4 (`D:\FH6\orchestrators\orch-abstract\reviews\faraday_mandala.md`, "Gate round 11"). All four are fixed in the dash; no new ruling was asked for. The fixes were noted under board r11 first: Penpot text `d58ddb16-34f3-8024-8009-1adcc2449058`, page `07 · FaradayMandala`, y 18000. Its v22d amendment is in `D:\FH6\dashes\faraday_mandala\boards\r11_notes_gate11.md`. The amendment was added to the same Penpot text at 11:27 UTC. No board r11 picture changes: the shift picture is a still, and the build now holds still there too.

The renders and measurements are in `rm28.log` (`D:\FH6\dashes\faraday_mandala\review\r11\`, `mockups/FaradayMandala/review/r11e/`). The render log's first line is `head e9fa613b … tree-changes 2`: the working tree held the v22d edits to `mod.rs` and the recipe. Those edits were committed unchanged as `2dd67095`, and the goldens were written at `2dd67095`. Corrected on 2026-12-22: this line said that v22e (`1a07ab67`, GF3) renders all 161 of those pictures byte-identically. That comparison was void. The real one is in "Render evidence corrected": 150 are byte-identical, and 11 idle pictures change by one level of 255 in one or two pixels.

**GF1 (RL5): the held shift flashed.** v22b's metal kept slewing its wavenumber toward the shift rpm for 20 frames after the shift point. Its contours, in the shift colour, sparkled at 10 to 15 Hz. Fix (`e9fa613b`): while the shift is held the shown wavenumber stops slewing, and it slews on once the rpm falls back under the shift point (test `the_metal_holds_still_while_the_shift_is_held_and_slews_on_after_it`). The audit verdicts on v22d, quoted from `rm28.log`:
- held 12–41: "general flashes faster than 3 Hz: 0 px"; "red flashes faster than 3 Hz: 0 px"; "covers at most 25% of any 10-degree field: yes (worst field holds 0 px2 of 21526)"; "no taller than the shift strip (42 px at scale 1.0): yes (tallest 0 px …)"; the WCAG count "NOT ASSESSED (30 frames is under one second at 60 fps; 0 px already flash more than three times within these 30 frames)".
- held 12–23: 0 px general, 0 px red.
- held 12–71 (one second ending in the 27-frame limiter hold): "general flashes faster than 3 Hz: 617 px within 4K 2077,1965 36x39 (10.0 Hz in 617 px)"; "red flashes faster than 3 Hz: 0 px"; worst field 617 px2; "tallest 27 px"; WCAG count "yes (617 px flash that often; worst field holds 617 px2)"; "flash audit: yes".
- held 45–71: only the strobe, 617 px at 10.0 Hz, 27 px tall, 0 px red; "flash audit: yes" apart from the WCAG count, which is NOT ASSESSED on 27 frames and is assessed on 12–71 above.

**GF2: static areas over 0.20.**
- Area 1 was the amber stage mark lifted by the band's glow. It is now drawn under `TICK_LUMA` (0.16), like the ticks (`e9fa613b`).
- Area 2 was the chrome lip's catch line, which became a static area of its own once the crown left. Plate v22b (`2dd67095`) does two things: it lowers the lip strip to 0.012, which alone moved it only from 0.234 to 0.230 (`rm26.log`); and it rolls the lip ring's highlights off under 0.17 on the runtime plates (knee 0.12, `cap_lip`, recipe test `the_lip_cap_keeps_the_lip_under_the_static_cap_and_leaves_the_rest`). A 0.19 cap left 0.205 in the render (`rm27.log`).
- Tools · Asset check Check 7: PASS.
- Static over the four states, verdict as it stands: "static structure stays at or below 0.2 (p95): yes", with no area marked over the cap. The lip is now area 6 (560 px, p95 0.182, max 0.186), the stage mark area 7 (472 px, p95 0.175), and the big area 1 has p95 0.194.
- Static over the sequence: areas 1 and 2 are marked over the cap (1,026 and 115 px at 0.927). They are the gear glyph's strokes that "4" shares in the four frames compared (the tool's own note: four pictures where readouts share strokes); the glyph is live data. "static structure stays at or below 0.2 (p95): yes".
- The round-11 HANDOVER's RL18 line quoted 0.189 from a `probe` of state 01 alone, while the static log said 0.205; that line is corrected below.

**GF3: the dimmed share.** 
Fixed in the dash, v22e (`1a07ab67`).
- Rerun first, as the finding asked, without a fix. Two back-to-back runs at 19221995 (dash, scaffold, dash, scaffold; `bench29.log`) put the dimmed share at 0.398 ms (1.494 − 1.096) and 0.350 ms (1.452 − 1.102). The finding stood.
- The fps gap is not the cause. The dash draws only on a new packet once it is settled (mock-udp sends 60 Hz), so its parked run shows 57 fps. The scaffold animates at every vsync and shows 73–76. A control run sent packets at 240 Hz so that both draw at every vsync (`bench30.log`). The dimmed share stayed at 0.365 and 0.377 ms.
- The cause, from the reports' stage rows:
  - The dash's own work (`build` + `draw`, 0.069 ms p50) costs no more than the scaffold's (0.073–0.075 ms).
  - The extra is in "swapchain view, encoder, kit render, `finish`" outside the kit's own timer (0.645 against 0.45–0.50 ms), i.e. wgpu encoding the frame's render passes in `finish`.
  - The dash records 7.0 passes a frame against the scaffold's 2.7. The mercury is optical glass under an environment map, so its glass layer takes a backdrop copy and a mirror mip chain every frame, parked included.
- The fix: with the throttle shut the metal settles flat (the tilt snaps to 0) and its key lamp goes out. A flat, unlit mercury disc renders black (at idle one or two pixels at its edge differ from a plain fill by one level of 255), so `draw_metal` then draws a black fill instead of the glass layer (`metal_dark`; test `a_flat_unlit_metal_is_a_black_fill_and_waves_bring_the_glass_back`). Under load the waves bring the optical metal back. This is a perf fix with no visible change, so it went straight to code (the dash's AGENTS.md, "Pipeline and review loop"):
  - 150 of the 161 renders are byte-identical to v22d, and 11 idle pictures change by one level of 255 in one or two pixels (corrected on 2026-12-22, see "Render evidence corrected"; the first comparison was void);
  - the four goldens rewrite byte-identically on WSL lavapipe (`goldens33.log`, no golden file changed).
- The bench of v22e is under "## Live bench". Parked runs fall from 7.0 to 3.3 render passes. The shares are −0.060 ms driving, −0.117 ms parked and −0.050 ms on dimmed frames (`bench33.log`). Two earlier runs of the same build gave dimmed shares of 0.056 and −0.194 ms (`live_bench_*_x32{a,b}.md`).
- In CPU per second the parked dash was never the heavier: 1.320 × 57.1 ≈ 75 ms/s against the scaffold's 1.160 × 75.9 ≈ 88 ms/s at `74266e44`.

**GF4: glance zones.**
- Build-up: the band's body is held at 0.98 of the shift colour's own light, with its middle at 1.8 times the body. The shift band's middle is at 0.66 (from 0.6), so the shift stays the brightest at the glance. Test: `the_build_up_band_stands_out_yet_stays_under_the_shift_band`.
- The `band` zone (16×64 at 4K 2142,1779) sits inside the 16 px band. At the glance's 960×540 it is 5 px wide, so its "dark" is the band's own blurred edge and glow, not what lies round it. It reads 2.0–2.1:1 whenever the band is lit, and this cannot be raised without widening the band.
- A `bandSide` zone (60×38 at 4K 2135,1760, straddling the band and the black beyond it) measures the band against its surround.

Every zone in every state, from `rm28.log`:

| State | gear | speed | rpm | strobe | bandTop | legend | mph | rpmunit | band | head02 | bandSide |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 01_idle | 13.9:1 yes | 8.2:1 yes | 7.1:1 yes | 2.0:1 no | 1.4:1 no | 3.0:1 yes | 3.0:1 yes | 3.1:1 yes | 1.1:1 no | 1.9:1 no | 2.1:1 no |
| 02_mid_cruise | 17.9:1 yes | 8.5:1 yes | 7.1:1 yes | 2.3:1 no | 3.2:1 yes | 3.0:1 yes | 3.0:1 yes | 3.1:1 yes | 1.1:1 no | 5.1:1 yes | 2.1:1 no |
| 03_redline_strobe | 17.9:1 yes | 5.3:1 yes | 5.2:1 yes | 13.1:1 yes | 3.5:1 yes | 3.0:1 yes | 3.0:1 yes | 3.1:1 yes | 2.0:1 no | 5.6:1 yes | 13.8:1 yes |
| 04_drift_braking | 17.7:1 yes | 8.2:1 yes | 6.8:1 yes | 1.9:1 no | 3.0:1 yes | 3.0:1 yes | 3.0:1 yes | 3.0:1 yes | 4.2:1 yes | 4.8:1 yes | 7.8:1 yes |
| h1_shift_held | 17.9:1 yes | 5.5:1 yes | 5.1:1 yes | 7.7:1 yes | 3.6:1 yes | 3.0:1 yes | 3.0:1 yes | 3.1:1 yes | 2.1:1 no | 5.3:1 yes | 9.2:1 yes |
| h2_limiter_held | 17.9:1 yes | 5.3:1 yes | 5.2:1 yes | 13.1:1 yes | 3.5:1 yes | 3.0:1 yes | 3.0:1 yes | 3.1:1 yes | 2.0:1 no | 5.6:1 yes | 13.8:1 yes |

Each "no" in the table, and what it is:
- **01 and 02:** the band is unlit at that place (`band` 1.1:1, `bandSide` 2.1:1), or it does not reach the top (01 `bandTop` 1.4:1). In 01 at idle the head is at 0 rpm (`head02` 1.9:1).
- **01, 02 and 04:** the `strobe` zone is the unlit end segment (1.9–2.3:1). It lights only on the limiter (03, h2: 13.1:1).
- **03, h1 and h2:** the `band` zone measures inside the lit band (2.0–2.1:1). Measured against its surround, the same band reads 9.2:1 (h1) and 13.8:1 (03, h2).

## Car-aware revs adopted (v23, after merging `origin/main` at `702f7df8`)
TJX, 2026-12-16: "can we please make revs normal on all cars with the option to customise", then "you gotta adopt the ones made already". The Coordinator asked for this before the panel. `origin/main` brought the car-aware revs (`8cf4f0a3`) and the shipped dashes' adoption (`08a41d8d`). The merge (`702f7df8`) had no conflict. The dash now keys every rev mark on the car's own revs (`Signals::limiter_rpm`, `shift_rpm`, `on_limiter`, `no_shift_cue`):
- **The arc's scale** runs to the car's limiter (`scale_top`: `limiter_rpm`, or `max_rpm` when the car gives none). This covers the band's fill, the half-thousand ticks, the numerals, the redline's end and the decay rate. Before, it ran to `max_rpm`, so on a car whose cut sits below EngineMaxRpm the band never filled.
- **The stage mark and the redline:** the amber stage mark runs from the first stage to `shift_rpm`, and the redline from `shift_rpm` to the limiter. Under `no_shift_cue` (top gear, or a car with no shift cue; RL17) the stage mark is left out. The redline stays, as a printed redline does in top gear.
- **The shift and the build-up** come from the shared `ShiftLights::update_split` on `shift_rpm` and its hysteresis (unchanged since v17). Under `no_shift_cue` it gives no stage and no shift, so the band keeps its rest light through the revs.
- **The limiter:** the white-hot band, the end strobe, the gear's limiter cue, and the cut's hold of the metal all run on `sig.on_limiter` (0.985 of `limiter_rpm`; since v24 all but the strobe and the cue run on `limiter_held`). They never ran on `max_rpm`, and they still show under `no_shift_cue`.
- **Kept on `max_rpm`:** only the metal's physics zoom (`physics::px_per_mm`), which sizes the cells at the engine's top rpm and marks no rev stage.
- **Tests:**
  - `the_arc_tops_out_at_the_cars_own_limiter`;
  - `with_no_shift_cue_the_band_never_takes_the_shift_yet_the_limiter_strobes` (top gear and `no_shift_cue`: no stage and no shift colour, while the limiter still turns the band white-hot and strobes);
  - `a_cut_below_the_engines_max_holds_and_strobes_on_the_cars_own_limiter` (cut at 8,000 against an EngineMaxRpm of 8,700: the latch, the cut's hold and the strobe start at the car's own limiter, and the band fills the arc there).
  - 60 passed, 1 ignored (`build35.log`).
- **Renders:** the review telemetry's limiter is the engine's max (8,700), and its fallback shift point stays 8,439. So no mark moves. Corrected on 2026-12-22: the comparison and the numbers this line cited (`v23_vs_v22e_identity.log`, `rm36.log`) were void, because the v22d exe drew the pictures. The real comparison and GPU times are in "Render evidence corrected". preview-export has no option for a limiter below the max, so that case is shown by the tests, not by a render.
- **Goldens:** on WSL lavapipe at v23: written, checked twice with 0 actual files, and rewritten byte-identical; no golden file changed (`goldens37.out`, `goldens37.log`). The all-dash check (run in parallel) failed only on ValkyrieLmp1, as at round 11. Run alone and single-threaded, ValkyrieLmp1 passes with 0 actual files (`valk38.log`): its red is the parallel run's drift, not a mismatch.
- **Workspace gate** on v23: fmt, check, clippy (`-D warnings`) and the workspace tests exit 0 (51 ok result lines), `dash_gates` 15 passed, the app builds (`wsgate37.log`, `wstest37.log`).
- Board r11: the adoption is noted in the same Penpot text as the gate fixes (`d58ddb16…`, penpot-3).
- The draw path is unchanged (same passes and draws), so the v22e live bench stands.

## Render evidence corrected (2026-12-22, head `6da2adaa`)
**What was wrong.** The script that built v22e and v23 ran `cargo build -p fh6-app --bin FH6_WheelDash -p preview-export`. `--bin` leaves `preview-export` out, so its exe stayed v22d's. The render logs name the right head, but the v22d exe drew the pictures.
- **Void:** the two "161 pictures byte-identical" results (`v22e_vs_v22d_identity.log`, `v23_vs_v22e_identity.log`), all of `rm36.log`, and the GPU times quoted for v22e and v23. Orchestrator · Abstract withdrew the GATE YES at `36f25364` and `249c2131`.
- **Still good**, because they were compiled from their own heads: `goldens33` and `goldens37`, the unit tests, `wsgate33` and `wsgate37`, and the live bench `bench33`.

**The head.** `ad2aac29` merges `origin/main` at `9cdcf267` (OSD batch 3), `d7f10f5a` merges it at `d8f9a89e` (the kit now draws a frame before it grows the glyph atlas), and `6da2adaa` merges `1c2336d9` (`check.yml`, on the Project Lead's word). No dash file changed. (`1c2336d9` has been on `main` since `aa0fb3a2`.)

**The real render** (`render41.log`, `built41.ok`): exe `15d5830e7b6f23f1`, built 08:50:22 UTC from `6da2adaa`; 176 of 176 pictures are newer than the start of the render. Compared with the v22d set (two copies, equal on all 161):
- 150 of the 161 pictures are byte-identical: `02`, `03`, `04`, `parked_dimmed`, sequence frames 10 to 59 and all 96 held frames.
- 11 differ: `01_idle` and sequence frames 00 to 09. Each changes in one or two pixels by one level of 255, at the metal's edge (4K 1958,1635: 7,9,11 becomes 8,9,11). List `pairs41.log`; crop pairs `v22d_vs_6da2adaa_pairs.png`.
- v22d always drew the metal as glass, so the switch between the black fill and the glass shows nowhere but in that one level, from frame 9 to frame 10. The glance, static and flash numbers of `rm28.log` hold for the 150 identical pictures.
- The fill saves draws and GPU time wherever the metal is flat and unlit:

| State | v22d: draws, GPU ms | `6da2adaa`: draws, GPU ms |
|---|---|---|
| 01 idle | 13, 0.236 | 8, 0.153 |
| 02 mid cruise | 13, 0.259 | 13, 0.257 |
| 03 redline strobe | 13, 0.253 | 8, 0.169 |
| 04 drift braking | 14, 0.340 | 14, 0.339 |
| shift held | 13, 0.265 | 13, 0.265 |
| limiter held | 13, 0.254 | 8, 0.168 |
| parked, dimmed | 14, 0.273 | 9, 0.187 |
| sequence p50 | 0.267 | 0.266 |

**Brand zone at 1:1** (TJX, 2026-12-16): the Porsche wordmark is 290 × 22 px and readable in the four states, both held states, parked and dimmed, two cockpit views, a sequence frame, a held frame and the 4,500 rpm variant (`brand_1to1_6da2adaa.png`).

**Windows gate on `6da2adaa`:** GitHub run 51012980962, all five jobs green: fmt, clippy (`-D warnings`), 1,675 tests with none failed (61 of this dash), `dash_gates` 15 passed, parity 20 of 20 (`gh_run_51012980962.log`).

**Goldens on `6da2adaa`** (WSL lavapipe): written, checked twice with 0 actual files and rewritten byte-identical; no golden file changed (`goldens41.log`). The check of the other dashes was stopped part way, because the limiter hold was about to change the head. The run that counts for the merge is the one on the final head.

The logs of this section are in `D:\FH6\dashes\faraday_mandala\review\r12\`.

## Limiter hold (v24, GF5; code `5884cee2`)
Orchestrator · Abstract's GF5, from the note of 2026-12-22 under RL13 (`REV-LIMITER-SPEC.md`): whatever changes between shift and limiter keeps its limiter look for 0.5 s after the last limiter frame, so an engine that bounces off its limiter cannot make a large area flicker. The Project Lead ruled on 2026-12-22 that it goes in before the panel. `bc665558` merges `claude/limiter-hold` (`7d202fe7`: PR 183 on PR 177, with `origin/main` at `aa0fb3a2`); both go to `main` ahead of this branch. `e4412b4b` takes that branch's next head, `22f6a0b6`: the shared shift lamps go dark 50 ms after the first stage. This dash releases its stages at once (`with_release(0.0)`), so nothing it draws changes.
- **One look, one switch.** `limiter_look` reads the kit's `Signals::limiter_held`; the dash's own 0.4 s timer (`CUT_HOLD_S`) is gone. It drives the white-hot band and its lit length, the ring the metal mirrors, the metal's cut, and the held rpm. While it holds, the held rpm and the rpm digits only rise, so neither the band's length, the metal nor the digits follow a bounce of 3% or more. The price: after a lift the rpm digits can show the peak for up to 0.5 s, or until the revs fall under the first shift stage or the gear changes, whichever comes first.
- **The strobe keeps `on_limiter`.** Its stretch is dark on the frames the engine is off the limiter.
- **The driver's limiter style** (`LimiterStyle`): the 10 Hz strobe, the 2 Hz breath, which never goes dark, or a steady light. The breath and the steady light last as long as the look, because a bounce would otherwise give them a dark phase at 8 Hz.
- **An upshift ends the look on its frame** (RL10). Where the new gear's packet still reads limiter revs (sequence frame 42, held frame 72), the look ends with those revs and no hold follows.
- **What moves against v23:** the cut starts and ends on the signal's own frame. v23's own timer ran one frame behind.
- **Tests:** `a_deep_limiter_bounce_moves_only_the_strobe` (3%, 5% and 8% at 8 Hz, at 60, 120 and 144 fps), `a_deep_bounce_cannot_flash_the_breath_or_the_steady_light`, `an_upshift_ends_the_limiter_look_on_its_frame`, `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`, `a_resume_on_the_limiter_shows_that_cars_revs`; the two cut tests now run on the real smoother.
- **Review tool:** no review sequence bounced deeper than 0.6%, so `preview-export --bounce PERCENT` now writes one (`review::bounce_sequence_frame`: a whole second at 8 Hz, then the revs rest under the limiter), for the flash audit of any dash.
- **The gatekeeper's answers** (Orchestrator · Abstract, 2026-12-22, about 11:00 UTC): yes to the four choices that go past the ruling. While the look holds, the held rpm and the digits only rise; the breath and the steady light run on the look; the strobe's stretch is dark on held frames off the limiter; the cut moves on the signal's own frame. The gate pictures may come from a local build of exactly this head until TJX allows the download of GitHub's program in this thread. `build42.log` shows the head, the cargo line that compiled `fh6-clusters`, the program's time and its SHA256.
- **Results on `e4412b4b`** (logs in `D:\FH6\dashes\faraday_mandala\review\r13\`):
  - **GitHub:** all five jobs green, 1,720 tests passed and 0 failed, 65 of them this dash's, `dash_gates` and `parity-dump` (20 of 20) included: https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51031294664 (`gh_run_51031294664.log`).
  - **Pictures against the `6da2adaa` set** (`main_set_vs_6da2adaa.log`, `limiter_frames_old_new.png`): 97 of 176 identical, all 20 stills among them. The other 79 are `sequence` frames 28 to 59 and `held_sequence` frames 43 to 89, every one from the first limiter frame on. They differ only in the metal, 118 to 203 px from the centre; the gear, the digits, the band and the strobe are pixel-identical. The cause is the cut, which now starts and ends on the signal's own frame, one frame sooner than the old timer. The program was a local build of the same code; its SHA256 is in the log. All 79 are named in the log and shown old over new, with the difference, in `pairs_sequence_all.png` and `pairs_held_sequence_all.png`. The 26 that move by more than 3 levels of 255 (`sequence` 28 to 31 and 43 to 51, `held_sequence` 43 to 46 and 73 to 81) are at 1:1 in `pairs_sequence_1to1.png` and `pairs_held_sequence_1to1.png`.
  - **Flash audit over a bounce** (`--bounce 5` and `--bounce 8`, frames 15 to 74; `after42.out`): 5% in Strobe yes, 617 px flash at 8.6 Hz where 21,526 px are allowed; 5% in Breath and in Steady yes, 0 px faster than 3 Hz; 8% in Strobe yes, 617 px at 8.6 Hz. Over the whole hold (frames 35 to 99) nothing outside the strobe's stretch moves by more than 1 level of 255, in all four. In Strobe the light follows the engine: 3 frames on, 4 to 7 off.
  - **Measurements** (`rm42.log`: 26 of 26 parts ran):
    - Glance, all six states: gear 13.9 to 17.9:1, speed 5.3 to 8.5:1, rpm 5.1 to 7.1:1, units and legend 3.0 to 3.1:1 (they need 2.5). All yes.
    - Static light: p95 0.194 over the stills and over the sequence, 0.153 without assets (the cap is 0.20). Near black: 0 px outside the envelope.
    - Flash: the limiter hold (sequence 30 to 41) yes, 617 px at 10 Hz, 3 frames on and 3 off, no red; held 12 to 71 yes, 617 px; held 12 to 41 (the shift) 0 px.
    - Flash over the whole sequence (0 to 59): the area yes (worst field 12,202 of 21,526 px²; 12,106 in the `6da2adaa` set), red 0; the strip height **no**, 135 px (113 px). That is the metal's contours moving through the pull and the upshift, not a light; every round has reported it.
    - Motion: no stall in the pulls, idle still. The spikes are events: the stages (frames 10 and 27), the limiter's first frames (held 43 to 45) and the gear change (held 73). At held 61 the strobe's 617 px come on in the same frame in which 77,700 px of flat metal go from level 1 to 0.
    - GPU per frame at 4K: idle 0.153 ms, cruise 0.257, limiter 0.169, drift 0.339, shift held 0.264, limiter held 0.169, parked and dimmed 0.187; sequence p50 0.266, p99 0.269 (the budget is 0.5).
    - Brand zone at 1:1 (`brand_1to1.png`): the Porsche wordmark, 290 × 22 px, reads in all twelve pictures; without assets the zone shows "TJX".
  - The bench and the goldens belong to the final head: see "Five-digit rpm (v25)" and "Live bench".

## Five-digit rpm (v25, board r12; code `90e256ad`)
**What was wrong.** On a car that revs past 10,000 the first rpm digit stood on the pod's frame: 15 px left of the window and 4 px outside the pod. I found it on 2026-12-22 while looking through v24's 12,000 rpm set. It dates from v17, which put "RPM" after the digits; the fit test went on measuring the digits from the old right edge, without the label. The 12,000 rpm renders of rounds 10 and 11 showed it too, and the closing reviews missed it.
- **Who sees it:** the driver of any car whose limiter or engine maximum is 10,000 rpm or more. The review car (8,700 rpm) and every golden have four digits.
- **The fix** (board r12, `1af19ecb-1215-8043-8009-22abee83f394`, under board r11): such a car gets five fixed cells at cap 40 (from 44), and "RPM" ends at x −336 (from −353), so the line is centred in the window with 19 px of glass on each side. The layout belongs to the car: nothing moves when the revs pass 10,000. An over-rev past 10,000 on any other car takes the same layout, so no digit can leave the window. Every other car keeps its layout.
- **Tests:** `the_readouts_sit_in_their_windows_and_the_gear_in_the_still_zone` measures the digits and "RPM" in the real Exo 2, in both layouts; `the_five_digit_rpm_layout_belongs_to_the_car` is new.
- **The head:** `6690997c` merges `claude/kit-layer-clear` (`7bd1ee4c`: `origin/main` at `81325db3`, PR 178, PR 183 and PR 200), the branch that goes to `main` ahead of this one. `8dda1c8d` then merges `main` itself at `97d7bf02`, where all of that has landed, with the specialist's three pages; `b87011db` drops this branch's doubles of `make_patch` and `neutral_luma`, which `main` now has.
- **GitHub:** green on `6690997c` (1,775 tests, https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51054214203) and, after the merge, on `b87011db` (all six jobs, https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51066860874).
- **Pictures** (`render43.log`, `v25_vs_v24.log` in `D:\FH6\dashes\faraday_mandala\review\r13\`; a local build of `da69e2aa`, whose code is `6690997c`'s, program SHA256 `3a15e4dc126d2f91…`, `build43.log`): the review car's set, the 4,500 rpm set and the set without assets, 188 pictures each, are byte-identical to v24. In the 12,000 rpm set the 60 frames of `sequence` are identical (they run the review car) and the other 128 pictures differ, as they should.
- **Not run for v25, on the gatekeeper's word** (2026-12-22, 12:32 UTC): the goldens, the bench pair and the brand crops. The liquid metal changes next (board r13), so all of it is measured on that head.

## The metal drawn anew (v26, board r13)
**What was wrong.** Three panels (v15 finding 5, v16d D16, `f58ac408` G12) sent the metal back for "hooks" and "nuts". Counted on v25's cruise render, the largest joined piece of light held 0.02 of all light, in 109 pieces; in the laboratory photograph (Kudrolli and Gollub 1996, Fig. 1a) it holds 0.60. The cause was the light, not the waves: a thin ring lamp and a key light at 42° draw contours round each cell. How it is counted: `SKILLS.md`, "Count the net".

**Board r13** (Penpot `2eadf2da-5ce1-80cf-8009-22c2b824a493`, page `07 · FaradayMandala`; `D:\FH6\dashes\faraday_mandala\boards\r13\`). R0 is yes twice on 2026-12-22, both with the brim (variant B): Orchestrator · Abstract at 14:07 UTC (`review\R0_board_r13.md`) and Lead · Design at 14:21 (`boards\r13_review_orch-reviewers\FINDINGS.md`).

**What the driver sees now**
- **Metal:** one lamp straight above and the band as a soft ring 4° off the axis (`metal.rs`). Level metal mirrors the lamp, so crests, troughs and saddles join into one net on black flanks, with one small dot in each cell. No key light falls on it. The lamp's picture is ours, made in ComfyUI (RESEARCH.md, departure 30).
- **Squares** below a third of the revs, hexagons in the middle, the twelve-fold weave above. At 3,000 rpm two squares fit between the gear's brim and the wall.
- **Band:** black acrylic when it is off, with no speckle. At the shift it is the pure family orange with a bright middle on the same hue. On the limiter it is white-hot, and its last 9° strobe.
- **Brim:** a 3 px roll of the lip's chrome at R 94 to 97 ends the waves round the gear.
- **Shift colour:** the family's orange on every car (rule F, `Palette::with_family_shift`). A brand within 60° of hue of it builds up in the family's pale blue (rule G): 17 of 37, Porsche among them, listed by the test `every_brand_keeps_the_family_shift_and_builds_up_in_another_hue`.
- **Gear numeral:** the shared entry plays at 0.7 of its slide and growth, and at 0.15 for a tenth gear, so no frame of a change crosses the brim (G23).
- **Scale numerals:** each stands 10 px outside the amber and red marks and 10 px off the necks, whatever its width and the car's limiter. Until now all were centred on one radius: on the review car the "8" touched the amber mark, and at a 12,000 rpm limiter the "11" lay on it. No panel named it. Board r13b (Penpot `fbd3b344-0d6f-80c8-8009-22e100eb4d87`, `boards\r13\r13b_numerals_clear_10px.png`); the test `no_scale_numeral_touches_a_mark_a_pod_or_the_logo_on_any_car` walks every limiter from 4,000 to 20,000 rpm. The first version stood 3 px clear; Lead · Design asked for 10 at stage 4.
- **The metal ends under the brim** (`METAL_EDGE`, R 95 to 96.5, a soft edge): at stage 4 single lit pixels of the waves stood along the brim's inner side.

**The plates and the composed picture have passed** (2026-12-22): Tools · Asset check at 16:01 UTC, plate v23, brim and lamp, nothing to change (`D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`, Check 8); Lead · Design's stage 4 at 16:02 UTC (`D:\FH6\dashes\faraday_mandala\review\r13\stage4_review_orch-reviewers\FINDINGS.md`), with the two small code changes named above, the numerals' 10 px and the metal's edge.

**The reviewers' conditions**

| Condition | Answer |
|---|---|
| Lead · Design 1: the shift is the real orange, brighter along its own hue | In code. `band_across` goes from the pure orange to its bright middle over a stop of its own, because a straight mix of the two is salmon. Test `the_lit_band_holds_its_hue_from_wall_to_middle`: 1.3° of hue at most. In the held shift the lamp takes the orange too. |
| Lead · Design 2: the metal's two tones run into each other | In code and in the lamp's picture. The ring's edges are 3° soft, and the lamp falls to black between 2° and 13° off the zenith. |
| P1: count the net again with the final lamp | Yes. Computed with the lamp's own picture: 0.88, 0.90 and 0.90 at 5,200 rpm with 10, 42 and 100% throttle; the hood at 0.68: 0.89, 0.91 and 0.90. On rendered frames of the pull (100%): 0.92 at 3,757 rpm, 0.68 at 4,416, 0.90 at 5,185, 0.53 at 6,284, 0.82 at 7,382 and 0.91 in the held shift. |
| P2: the brim's one glint | Yes. 0.27 on the key's side, 0.006 to 0.008 opposite, 0.023 round the rest; it turns with the light (228, 202, 250°); the roll is 3 px, 2.5 px at half height. |
| P3: the slits at the neck joints | Gone. The neck ends in one dark line along the dish. |
| P4: edge lines on pods and necks | Yes, all round on every light: pods 0.068 at the least, 0.09 to 0.10 in the middle, 2.6 to 7 times the face; necks 0.084 at the least. |
| C1: the metal never flares | In code. The lamps go out with the waves' height and steepness (departure 31). `light_tests.rs` steps every lift, throttle-on, three gear changes and the limiter's cut, and holds the mean light under 1.015 of the brighter settled picture. |
| C2: flash through a first-gear pull | `preview-export --revs-motion` writes one (`pull`). Crests pass at 1.6 a second at most (4 until v25). On the first rendered pull the worst 10° field holds 5,584 px² of the 21,526 allowed, and nothing flashes red. The strip-height line says no (61 px): it is written for lamps, and Lead · Design ruled on 2026-12-15 that moving waves do not fail it. |
| C3: the band's glow crosses the necks | Yes, the code draws the glow over the plate. |

**What C1 costs.** The metal is a little dimmer than the board under a part throttle: 3% at 42% and 5% at 10% throttle in the hexagons, about 21% at 42% in the squares (computed). At full throttle nothing changes.

**The lamp's picture** (`lamp_head_env.png`, 512 px, octahedral): SDXL seed 81213 painted at 0.36 over a drawing of ours, a disc of milky glass with twelve dim lamps. The recipe keeps the picture's relief and gives it our own fall-off, so the net joins whatever the picture does.

**Plate v23** (`hardware_*.png`, `brim_*.png`): the channel and the lip are lathed, the band is black-and-white acrylic (the ComfyUI etch is gone), the pods are crowned meshes with brushed faces and a bright cut edge, the necks are bead-blasted with a dark joint at the dish, and the brim is a plate of its own, two stops under the plate's exposure. Measured over black on the three lights (`D:\FH6\dashes\faraday_mandala\review\r13\v23\final\`):

| Measure | Light 1 | Light 2 | Light 3 | Asked |
|---|---|---|---|---|
| p95 / brightest | 0.070 / 0.337 | 0.076 / 0.337 | 0.084 / 0.337 | 0.20 / 0.35 |
| Lip, brightest 10° over darkest | 7.2 | 7.1 | 7.3 | 7 |
| Pod faces, p5 to p95 | 2.8 and 3.2 times | 2.5 and 4.4 | 4.1 and 2.8 | about 2.3 to 3.5 |
| Unlit band, median | 0.0028 | 0.0028 | 0.0028 | over 0.002 |

The windows' glass keeps its two faint strips on every light, on purpose since Asset check 4.

**A test that measured itself.** GitHub's first run of v26 (51091898153) failed the gear-change test: 4.6% over the brighter settled picture, where 3% was allowed. The test took the metal's mean light every 7 px, against waves of 22 px, and was up to 13% off. Every 3 px it is within 1%, and the metal then stays under the settled pictures in all 19 cases (computed frame by frame on the CPU). The limit went from 3% to 1.5% at the same time.

## Closing review (v26: board r13 and r13b, plate v23, code `a759b444`)
Every line is answered on this build. The gate sent `c21703bb` back for one thing: the held shift was darker than the limiter, because the metal fell back on the frame the shift came on. `ab5fd3ea` raises the metal's light from the shift point on (`metal::SHIFT_LEVEL`, 0.9 to 1.13), two tests hold it, and nothing else of the dash changed. `a759b444` only names a new field in the plate's light rig that came with `main`; the plate's scene is the same. Both sides were drawn with programs of the same tools: of 740 pictures 539 are byte for byte the same. The 201 that differ are the still of the held shift with its two crops and 198 motion frames: 125 in which the shift is held and 73 at the start of the limiter, while the metal lies down. Nothing outside the dish moved (`cmp50.log`). What the change touches is measured again (`rm50.log`). The other numbers were measured on `f698fe21`, which is the same code outside the shift.

Logs and pictures are in `D:\FH6\dashes\faraday_mandala\review\r13\v26\`. This round: `build50.log` (old program from `c21703bb`, new one from `82e5b5aa`, clean trees, new program SHA256 `b810d450f0f12e5e…`; built again at `a759b444`: the same but for 24 of 11.4 million bytes, the linker's time stamp and id), `render50.log`, `cmp50.log`, `rm50.log`. The round before: `rm45.log` (all measurements), `sets45.log` and `r45_*.log` (the seven picture sets), `build48.log` and `exe44.txt` (program of `f698fe21`), `v26_vs_6da2adaa.log`, `gold49.log`, `chain48.log` and `bench48.log`. The plate's own numbers are in `..\v23\final\`.

**Checks:** GitHub's check is green on `a759b444`: [run 51140772230](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51140772230) (2,010 tests passed, 0 failed; clippy and fmt clean). Its golden run too: [run 51140858858](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51140858858), all 392 pictures in git byte for byte, both times the same.

### The gate's conditions (R0 of board r13), measured on drawn frames
| Condition | Answer | Evidence |
|---|---|---|
| P1, the net with the final panorama | yes | The largest joined piece at 5,200 rpm holds 0.88, 0.91 and 0.90 of the lit area at 10, 42 and 100% throttle in the cockpit, and 0.91, 0.92 and 0.92 in the hood (`look48_count.log`). At 3,000 rpm the squares stay single marks, as on the photograph |
| P2, the brim | yes | 3 px, one glint 28° long on the key's side (225°), 0.24 at its brightest; the rest of the ring stays under 0.034 (`gate48.log`) |
| P3, the necks | yes | no dark slit on either side (`necks_6x.png`, from the cruise; Asset check 8). On the left the band's glow lies over the joint; on the right the neck meets the unlit black channel |
| P4, the edge line | yes | pods and necks carry it (Asset check 8) |
| C1, no flare | yes for its four events | Mean light of the metal, ring 125 to 196 px, frame by frame (`flare.log`, `lift48.log`). Lift from full throttle: it only falls. Throttle-on: it rises and never passes the settled level. Upshift: it dips from 0.056 to 0.041 for three frames and settles at 0.052. Limiter's cut: it only falls |
| C1, what it does not cover | named here | Where one pattern hands over to the next in a first-gear pull, the light stands higher for a moment: squares to hexagons 0.057 against 0.050 after it, for four frames (frames 38 to 41); hexagons to twelve-fold 0.062 against 0.059 before it, for three (84 to 86). Side by side I see no flash, and the flash audit of the pull passes. At the shift point the light steps up with the band, from 0.070 to 0.077 (held frames 9 and 10); until `c21703bb` it fell there |
| C2, the first-gear pull | yes | worst 10° field 5,591 of 21,526 px², WCAG count yes, red 0 (`rm50.log`; 5,584 before the new level) |
| C3, the glow over the necks | yes | the same crop |
| C4, `main` first | yes | `39031d5a` is merged in |

The pictures at 10 and 100% throttle, those in the hood and the `lift` run come from a one-off program: a scratch copy of `f698fe21` in which only the review states, the views and that run differ. It draws the cruise byte for byte like the branch's own program. They are in `throttles_and_hood\`, the run's 264 frames in its folder `lift\`. The two hood stills of the shift and the limiter were drawn again with the same program at `82e5b5aa` (`hood\`).

**Named for the panel:** on a fast pull the cells trail the revs. At 8,370 rpm in first gear a cell is 17 px wide and 12 px once it settles; in the review's third-gear pull it stood at 49 px (Orchestrator · Abstract's measurement). That is the price of at most 1.6 crests a second, which keeps the pull inside the flash limit.

### Pre-check for a build (`PRE-CHECK.md`), printed by the tools
| # | Answer | Output |
|---|---|---|
| 2, the strobing piece | yes | `check.py board` on held 30, 63 and 60: `1 strobing parts, largest (36, 39) px`. `vr diff` of 63 against 60 at delta 12: `changed area: 2076,1965 36x38` |
| 3, white-hot lit, dark off | yes | the same run: `yes board` (no red, no halo) |
| 4, the held shift is brighter than the limiter, lit or dark, and differs from it without colour | yes (what is brighter elsewhere: RL11) | the same run: `light: shift 27.2k, limiter on 26.7k, off 26.2k`, `yes board`. The stills h1 and h2: `shift 27.6k, limiter on 27.1k`; in the hood `shift 12.5k, limiter on 12.3k` (h2 has no dark half, so it is given twice, and the tool says for it: `limiter on and off are the same picture`). Without colour (`vr cvd` of h1 and h2, `line4_without_colour.png`): the shift is a dish full of waves, the limiter an empty black one with the strobe |
| 6, the blur test | yes | gear 13.9 to 17.9:1, speed 5.7 to 9.1, rpm 5.3 to 7.5, print 2.9 to 3.2 (2.5 asked), in the four states, h1, h2, held 9 and held 10 (`rm45.log`, `rm50.log`). One test zone prints no at 1.9 to 2.0:1 (`band`): it lies inside the lit band, so it measures the band against its own flank. The zone that takes in the black beside it (`bandSide`) reaches 7.1:1 at the last build-up frame, 7.9 at the shift and 13.2 on the limiter |
| 7, static parts | yes | `relative luminance: static p95 0.194` |
| 8, the brand zone | yes | the Porsche lettering, 1:1 crops in `brand\` |
| 14, program, logs, flash, pages | yes | the program is newer than the code (`build50.log`). `vr flash` over held 12 to 71, the held shift and the limiter: `flash audit: yes`, `worst field holds 617 px2 of 21526`; held 12 to 41 alone: 0 px. Over held 0 to 59, the drive sequence and the pull its height line says no (62, 78 and 61 px): the digits and waves of the pull, no strobe, area and count yes. HANDOVER, README and spec are read against board r13b |

### Rev limiter (RL1–RL22, `REV-LIMITER-SPEC.md` §4)
- RL1 yes: the band round the dish is the one rev instrument, black acrylic in the dish's own hardware. No row of dots or pods.
- RL2 yes: tests `the_band_turns_on_the_shift_latch_frame`, `the_limiter_implies_the_shift_at_every_osd_shift_point`.
- RL3 NOT ASSESSED: no lens. The lit band is light behind acrylic, with a hot middle and a glow.
- RL4 yes: rest (the primary, or the family's pale blue), build-up (the same, held under the shift's light), shift (the family's orange on band, lamp and metal), limiter (a white-hot band over the flat black dish, its end strobing). Pictures 01, 02, h1 and h2.
- RL5 yes: while the shift is held (held frames 12–41) nothing flashes, and no frame changes more than 0.07% of the picture (`rm45.log`, "held flash 12-41" and "held motion"). Over two whole seconds at the shift point: test `the_band_is_steady_at_the_shift_point_and_only_its_end_strobes_on_the_limiter` (120 frames).
- RL6, RL7 yes: tests `the_limiter_implies_the_shift_at_every_osd_shift_point`, `the_shift_holds_until_the_rpm_falls_the_hysteresis_under_the_shift_point`.
- RL8 yes: every threshold is `shift_rpm`, `limiter_rpm` or a signal of the kit.
- RL9 yes: lit on the first limiter frame (test `the_band_is_steady_at_the_shift_point_and_only_its_end_strobes_on_the_limiter`).
- RL10 yes: test `an_upshift_ends_the_limiter_look_on_its_frame`.
- RL11 yes by the spec's own check, the glance of the last build-up frame against the shift frame: the band top's bright level goes from 0.327 (held 9, 3.6:1) to 0.358 (held 10, 3.9:1). The strobe lit is 12.5:1. In every gear with a shift cue the held shift is the brightest the rev element shows before the limiter: the light of dish and band (97 to 262 px from the middle, in thousands) steps from 16.1 to 17.2 on the shift's frame, and the metal's mean from 0.070 to 0.077. As a whole picture the held shift is brighter than the settled limiter, lit or dark: 27.2 against 26.7 and 26.2; the stills h1 27.6 against h2 27.1; in the hood 12.5 against 12.3; 26.8 against 26.4 on an engine that stops at 4,500 rpm and 27.1 against 26.4 at 12,000 (`othersets50.txt`). Tests `the_shift_band_is_the_brightest_the_band_shows_before_the_limiter`, `the_metal_keeps_its_light_at_the_shift_whatever_the_brand` (all 37 brands: 36 step up or stay level; after Lamborghini's green, the brightest brand, it misses by 1.5% or less) and `the_shift_orange_never_clips_on_the_metal`. On `c21703bb` this answer was wrong: I had claimed the level and not run `check.py board` on the build.
  - What is brighter than the held shift, measured on every review frame (`frames_light.log`):
    - (a) The last build-up frame as a whole picture, 27.5 against 27.1: rpm and speed step back from white to 206/208/212 and 197/200/203 at the shift, the values of board r13.
    - (b) The limiter's first three frames, 31.4, 29.2 and 27.8 (held 43 to 45): the band is already white while the metal still lies down. One rise, no flash.
    - (c) The top gear above 8,100 rpm, up to 18.5 on dish and band and 30.9 as a picture (`revs_motion/exact`, frames 131 to 160): it has no shift cue (RL17), so the band keeps its resting light up to the limiter.
    - (d) The resting band for its area: 0.41 at the glance (state 02 and the top gear) against the shift's 0.36. The family's orange holds at most 0.287 of luminance, the pale blue 0.63. The shift stands out by its hue and by the dish.
    - (a) and (b) are as drawn and ruled (Orchestrator · Abstract, 2026-12-22 19:24 UTC). (c) and (d) are older than this round, which changed neither.
- RL12 yes: the whole 270° band and the metal change, not a hue on a thin strip. Not read blind on this build (rule 2).
- RL13 yes: over the 27-frame hold (held 45–71) only the strobe flashes: 617 px² at 10 Hz, 3 frames on and 3 off, 27 px tall in a box of 36×39 px, red 0. The second that ends in the hold (held 12–71) passes the WCAG count with the same 617 px². So do bounces of 3, 5 and 8% (`revs_motion/bounce`, frames 12–101). There the dark half lasts 4 to 5 frames instead of 3 (8.6 Hz at most): the kit's strobe starts lit on each hit of the limiter, and the engine of that run leaves the limiter eight times a second.
- RL14 yes: tests `under_reduced_flash_the_limiter_breathes_and_never_goes_dark`, `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`, `a_deep_bounce_cannot_flash_the_breath_or_the_steady_light`; on frames, over the same three bounces: 0 px² flash in either style.
- RL15, RL16 yes: the sets at 4,500 and 12,000 rpm. The red mark runs from `shift_rpm` to the car's limiter, and every numeral stands 10 px clear of the marks, the pods, the necks and the logo on every limiter from 4,000 to 20,000 rpm (test `no_scale_numeral_touches_a_mark_a_pod_or_the_logo_on_any_car`).
- RL17 yes: test `with_no_shift_cue_the_band_never_takes_the_shift_yet_the_limiter_strobes`; the revs run's top-gear phase.
- RL18 yes: static p95 0.194 (cap 0.20).
- RL19 yes: in the colour-blind panels of 02, 03 and h1 the shift and the limiter differ by brightness, by the flat dish and by the end's strobe.
- RL20 no in this build, found by the panel: the gear's pulse was counted and never drawn (`HeroGear::update`), so the gear carried no sign on the limiter. The band does wrap the gear. Since the film round the thin tube round the gear is the sign: orange at the shift, white on the limiter.
- RL21 yes: departures 30 to 32 in `RESEARCH.md`, `spec.md` and the family spec.
- RL22 yes: h1, h2, `held_sequence/`, `revs_motion/` and the two limiter sets.

### Checklist (`CLUSTER_PROMPT.md` lines 1–44)
- 1–4 yes: no button mask; live telemetry only; no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; no allocation in a warm frame (`dash_gates`).
- 5 yes, on the free card (`bench48.log`): 01 to 04 take 0.143, 0.279, 0.176 and 0.372 ms, the held shift 0.289, the held limiter 0.176, parked and dimmed 0.177; the sequence p50 0.287 and p99 0.293 ms. The limit is 0.5.
- 6 yes: the dash's own share of the CPU per frame (p50 minus the scaffold's) is 0.098 ms driving on `f698fe21` with the processor full of other work, and −0.006 in the calmer run before it; parked 0.011 and dimmed 0.038 ms. The limit is 0.3 ("Live bench", v26).
- 7, 8 yes: rpm, speed, gear, band and strobe change on the data's frame; the dash draws only when the host asks.
- 9–12 yes: Rust only; every commit by `TJX <TJX@Ngage.com>` without a trailer, no name or private path; nothing deployed; no new dependency.
- 13 yes: GitHub's run ran clippy over every target with `-D warnings` (which is `cargo check` and more), `cargo fmt --check`, every test of the workspace with `dash_gates` (19 passed), and the release builds of the tools and `asset-forge`.
- 14–18 yes: premultiplied linear light, the band and the strobe added over the acrylic; every sweep clamped to the arc; the set without assets renders (static p95 0.152; the lamp the metal mirrors is one of the missing files, so there the held shift stays under the limiter, 23.2k against 27.1k; a shipped version always has the files); MSDF text in the user's font; `stretch` finds 0 px outside the envelope plus 40 px.
- 19 yes: the four goldens were drawn on lavapipe in WSL from a copy of `f698fe21`, after another dash, which is the order of GitHub's run (`gold49.log`). Drawn alone, 4 to 13 pixels of each come out one step different, and GitHub's run on `5c97cef8` was red for that. No golden shows the held shift, so the new level changes none: on `a759b444` GitHub drew all of them twice again, green ("Checks" above).
- 20, 21 yes: palette roles and the family's tokens; the metal, the ring and the lamp's map are the kit's (`optics.md` §7).
- 22 yes: the gear leads at 13.9 to 17.9:1, then the band, the speed (5.7 to 9.1:1) and the rpm (5.3 to 7.5:1).
- 23 yes: as line 22; units and legend 3.0 to 3.2:1 (2.5 asked). The unlit stretches of the band carry nothing.
- 24, 25 yes: round (1920, 1835), cockpit only; `RESEARCH.md` names the benchmark and departures 1 to 32.
- 26, 27 yes: dish, pods and logo stand apart on black. Plate v23, the brim and the lamp: Asset check PASS, all seven pictures (Check 8, 2026-12-22 16:01 UTC). Lead · Design, stage 4: PASS (16:02 UTC); its two small changes are `ec24c719`.
- 28 yes: only the band's last 9° strobe, 3 frames on and 3 off. The shift is steady. No frame of a gear change is blank or doubled.
- 29 yes.
- 30–33 yes: board r13 (R0 yes twice) before plate and code, board r13b before the numerals moved; Penpot page and board ids in `README.md` and `AGENTS.md`; Blender and ComfyUI through `asset-forge`; Asset check's record is `D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`.
- 34 yes: every render, plate, golden and bench through `gpu-lock`, on the PC's card or on lavapipe.
- 35 yes: TJX has not written in this chat; the two R0 answers are the reviewers' and are quoted as theirs.
- 36 yes: `mockups/FaradayMandala/index.html`.
- 37 yes: the 60-second bench ran against `mock-udp` without an error: 4,367 frames, receive → present p50 1.436 and p99 3.538 ms, CPU per frame p50 1.372 and p99 2.143 ms, beside the scaffold's 1.274 and 1.751, all with the processor at 99%. In the calmer run: 0.937 and 3.091, 0.936 and 1.811, beside 0.942 and 1.627. The 60-frame sequence has no stall and no spike.
- 38, 39 yes: findings and yes or no only; every no is reported.
- 40: the panel is Orchestrator · Abstract's, after the gate.
- 41 no, and it cannot be fixed afterwards: the goldens and the reuse inventory were written late in the first round.
- 42 AHP1 no (late), as before. AHP2, AHP3 and AHP8 against the experiment: the crests join as on the photograph (largest piece 0.91 of the light, the photograph 0.60). The rest yes.
- 43 OOP1–OOP11 yes. OOP9: parked and dimmed 0.177 ms.
- 44 DGM: DGM7: area and WCAG count yes over 0–59 (worst field 6,556 of 21,526 px²), over a whole first-gear pull (5,591) and over the same pull at the largest user scale (3,294 of 10,982); red 0 everywhere. The strip-height line stays no where the waves or the digits move (up to 78 px): live motion, not a strobe (Lead · Design, 2026-12-15). DGM14 no: the OSD's close can replay a gear change (request 9). The rest yes.

### Checklist (V1–V26)
- V1 yes: the reviewers' conditions (P1 to P4, C1 to C4) and the "sent back when" list of `TASK.md` were fixed by 14:21 UTC, before the first v26 render.
- V2 no: the builder's look is not cold. Rejection patterns looked for on 1:1 crops: flat widgets, faint texture, stuck-on parts, tinted glass: none found by me.
- V3, V4, V5, V13: answered once at v18e, not asked again (rule 2).
- V6, V7, V10 yes: the glance values above, six states.
- V8 yes: gear cap 116, speed 60, rpm 44 (40 with five digits), numerals 20.
- V9 yes: no digit flashes on the limiter.
- V11 yes: static p95 0.194; the three specks over the cap (7, 2 and 1 px) are strokes the digits share in the four pictures. Over four frames of the sequence it is 0.194 too, and the marked areas are the gear's and the digits' shared strokes.
- V12 yes.
- V14, V16 yes: the render against board r13's states (`stage4_metal.png`); the one departure is the numerals (board r13b).
- V15 yes: net and black in the photograph's proportion (line 42).
- V17, V18 yes: Asset check's record names each part.
- V19 NOT ASSESSED: no glass instrument.
- V20 yes: 0 px outside the envelope.
- V21 yes: idle frames still, no stall, no spike in the sequence.
- V22 yes: as RL13. V23 yes: test `a_gear_change_slips_half_a_wave_then_regrows_without_a_cut`, frames 39 to 50.
- V24 yes: the held sequence's one spike, frame 10, is the shift coming on; on the settled limiter only the strobe changes (0.07% of the picture).
- V25 yes: the before pair (mean dE 10.63; sheet `docs/handover-shots/cluster-faraday_mandala-before_after.png`).
- V26 yes: each new golden was opened before it was accepted. Against the old ones the mean dE is 1.80, 3.30, 1.58 and 3.19 for 01 to 04: the metal, the plate, the band and the scale of v26, all meant.

### Motion (IM1–IM12, `instrument-motion` section 7)
- IM1 yes: every moving thing has its row in the motion plan of `SKILLS.md`.
- IM2 yes: band, metal, lamp and digits read the one held rpm and the one limiter state of the frame.
- IM3 yes: through a bounce of 3 to 8% only the strobe's stretch moves (test `a_deep_limiter_bounce_moves_only_the_strobe`); a lift lets go on its frame.
- IM4, IM5, IM6, IM8, IM9 NOT ASSESSED: no gear wheels, no turning sprite, no moving part over the plate, no stop.
- IM7 yes: the plate cross-fades three light angles, the lamp over the metal leans with the g and rests with it.
- IM10 yes: no start-up flourish; after a gap everything stands on the live value (tests `a_resume_snaps_the_surface_and_replays_nothing`, `a_resume_replays_no_gear_change`).
- IM11 yes: held 12–41 has no flagged area; held 45–71 has one, the strobe, 3 on / 3 off, in a box of 36×39 px.
- IM12 yes: `animating()` is false once the waves, the lamp and the band rest (test `an_idle_dash_settles_and_stops_animating`); reduced flash leaves the phase slip out.

### What the review set could not show
- The hood is not in the review set, because the catalog lists this dash for the cockpit only. A one-off program drew it for the gate (table above).
- The game itself: g-force signs and the packet's cylinder count are not checked on a real lap.

### The f58ac408 checker's confirmed items, after v26
Round 10 answered every item and round 11 said what it changed (both above). v26 changes these; the others stand as recorded there.
- **Void, the part is gone:** G14 (lamps), G21 and G45 (the lamps against the speed and the golden rule), G13, G17, G33 and G50 (the opal and its etch; the band is black acrylic since question 271).
- **G1 (the lip's catch line):** plate v23's lip is 0.337 at its brightest and its p95 at most 0.098 (asset check 8). Static p95 over the four states 0.194.
- **G2 (shift and limiter one picture, RL4):** the shift is an orange net under an orange band; the limiter is a flat black dish under a white-hot band.
- **G3 and TV4 (the snap at frame 27):** the sequence has no spike. The held sequence has one, frame 10, where the shift comes on.
- **G4 and DGM7 (flash over 0–59):** the worst 10° field holds 6,556 of 21,526 px² (6,023 before the new level), the WCAG count passes and red is 0. The strip-height line stays no at 78 px (115 px at v20d): moving waves and digits, ruled live motion.
- **G11 (`KEY_SHARE`, the metal without its cue):** the constant is gone. The lamp the metal mirrors leans with the g-force on the slosh spring (departure 30).
- **G12, TV1 and TV2 (hex nuts, not metal):** the waves draw the net of Kudrolli and Gollub's photograph (1996, Fig. 1a) with joined crests: the largest piece holds 0.91 of the lit area in the cruise, 0.60 in the photograph. Lead · Design's stage 4: PASS.
- **G15 and G16 (grey or flat windows):** real black glass in plate v23 (asset check 8).
- **G18 (the neck's joint):** no dark slit at the band (condition P3; asset check 8).
- **G19 (labels):** units and legend 3.0 to 3.2:1, against the 2.5:1 of Update 11 ruling 1.
- **G23 (the entry of gear 10):** a two-digit gear enters with 0.15 of the kit's slide and scale (`entry_share`), and the test asks the still middle on every frame of the entry.
- **G25 (no assets):** static p95 0.152 over the four states.
- **G26 (stale comments):** read against the code again; the last that still named the opal, the lamps and smoked windows are corrected in `c07f1e46`.
- **G27 (a numeral under a neck):** it is left out, never half hidden (`numeral_on_neck`; departure 20).
- **G30 (boards older than the build):** boards r13 and r13b are v26's own.
- **G37 (the gear change reads as noise):** the waves slip half a wave and grow again, never brighter than the settled picture before or after (condition C1; test `a_gear_change_slips_half_a_wave_then_regrows_without_a_cut`).

## Review panel (2026-12-22, head b7c9c845)

Run by Orchestrator · Abstract from the prepared packet: six fresh seats, once each, then the checker, once. Pages on the FH6 drive: `D:\FH6\orchestrators\reviewers\FaradayMandala_b7c9c845\` (`seat_*.md`, `CLAIMS.md`, `checker.md`); work list: `D:\FH6\dashes\faraday_mandala\review\panel_r3\FINDINGS.md`. Code under review: `a759b444`.

| Seat | Agent | Lines answered no | Not assessed |
|---|---|---|---|
| Design director (hat 3C) | `hmi-design-director` | closing 27, 42; V14 to V18; AHP1, AHP2, AHP4, AHP12; RL4, RL20 | V19, AHP6, OOP4 |
| HMI/UX lead | `hmi-ux-lead` | closing 44; V5, V6, V12; DGM2, DGM3, DGM8, DGM14; RL16, RL18, RL19, RL20 | V4, OOP6 |
| Research scout | `research-scout-lead` | closing 42, 44; V13, V14, V15; AHP1, AHP2; DGM10, DGM15; RL15, RL21 | AHP6 |
| Technical artist | `tech-artist-lead` | closing 27, 32, 41, 43; V17, V18; KPR5, KPR7; AHP4, AHP12; OOP3; RL18; FG1, FG5, FG7, FG8; TV2, TV3 | OOP4 |
| Rust systems lead | `rust-systems-lead` | closing 7, 41, 44; KPR7; DGM14; RL13, RL16 | parts of OOP9, DGM12, DGM15 |
| QA and release lead | `qa-release-lead` | closing 35, 39, 41 to 44; OOP9; DGM14, DGM15 | closing 40, DGM12 |
| Checker | `review-panel-checker` | 49 points: 44 confirmed, 3 in part (4, 11, 49), 1 not confirmed (8), 1 with nothing to open (30) | |

What became of each confirmed point (the build thread fills in the evidence before the change panel):

| Points | What | Now |
|---|---|---|
| 1, 24 | the scale loses a thousand and its tick; tests at RL15's eight limiters | done in `99f24094`: a figure or a tick at every thousand on any car (`no_thousand_goes_without_a_mark_on_any_car`) |
| 2, 3 | scale figures 1.8 to 2.3:1, red 1.8:1, amber 2.2:1 at the glance | figures 2.5 to 3.3:1 with the draft of the new hardware; the strips are a rod of glass now, their 3:1 is shown on the final plate |
| 4 | band's middle over .50 at rest, darker as the build-up starts | new levels since `99f24094`; the number follows on the final plate |
| 5, 6 | no limiter sign at the gear; build-up against shift almost by hue alone | the thin tube round the gear is the sign (board r14): dark until the shift, 3.1:1 at the glance in orange and in white with the draft hardware; without colour the shift shows by it too (`review\film-bar_2026-12-22\cvd\`) |
| 7, 10, 11, 12 | peach limiter; net cut at wall and brim; metal 21% darker than the board; dish not nameable | the limiter runs white in the code; wall, brim and metal are shown on the final plate |
| 9, 15 | OSD close replays a gear change; a driver's own font (shared code, with the coordinator) | with the coordinator |
| 13, 14 | rpm digits late in a pull and resting at the limiter's peak | 13 done in `99f24094`. 14: the digits followed the rpm for one build, the flash maps of the 3, 5 and 8% bounces marked three of them at up to 30 changes a second, and Lead · Design let them rest on the peak under power (RL13, note on rev figures, 2026-12-22 23:35 UTC); done in `37a064fe`, maps `review\film-bar_2026-12-22\flash_bounce\resting_digits_*.png` |
| 16 to 21 | hardware: edge lines, necks, contact shadow, lip, lamp, FG1 photos, speckle | the final plate |
| 22, 23, 25 to 28 | `animating()`, a test that cannot fail, unused maps, mesh builders, comments, matrix page | done: `99f24094`, and the comments in the commit that adds this section |
| 29, 31 to 42 | evidence and handover | 31 done with this section; the others with the final build |
| 43 to 48 | RESEARCH.md | done in `99f24094` |
| 49 | late and beyond repair: closing 35 and 41, AHP1, V2, DGM15 | reported |

## Before and after pair
- Before: `mockups/_before/FaradayMandala/02_mid_cruise.png` (the scaffold, kept at the start).
- After: `mockups/FaradayMandala/02_mid_cruise.png` of v26 (code `a759b444`; the sheet was made from `f698fe21`, and the cruise is the same since: `c21703bb` and this build draw it byte for byte alike).
- Sheet: `docs/handover-shots/cluster-faraday_mandala-before_after.png`. The four states of the same render set at 1:1: `docs/handover-shots/cluster-faraday_mandala-0{1..4}_*.png`.
- The versions before it: v19c (`eb0fbee2`) in `D:\FH6\dashes\faraday_mandala\renders\2026-12-15_v19c\`, v18e in `2026-12-15_v18e\`; `git log` of the handover pictures has both.

## Assets and masters
- **Runtime (git), v26:** `assets/clusters/faraday_mandala/hardware_0..2.png` (1400×560 at 1:1, plate v23 for three light angles), `brim_0..2.png` (208×208, the gear's brim for the same three) and `lamp_head_env.png` (512×512, octahedral, the lamp the metal mirrors). All seven come from one card job on 2026-12-22, 15:40 to 15:41 UTC, with the recipe of `cc2ba63a`.
- **Masters, v26** (`D:\FH6\dashes\faraday_mandala\masters\`): `hero_faraday_mandala_hardware\beauty_0..2.png` (2800×1120, 16-bit), `hero_faraday_mandala_brim\beauty_0..2.png` (416×416, 16-bit), `comfyui\faraday_mandala_lamp_head.png` (4096 px, seed 81213) and its 1024 px base `faraday_mandala_lamp_head_base.png`. The base and the master agree (asset check A12: difference 0.02 of the contrast; `review\r13\v23\lamp_head_a12.png`). Plate v22b is kept in `_v22b\`.
- The lines below are the plates up to v22b and the opal etch, which the acrylic band replaced.
- Runtime until v25: `hardware_0.png`, `hardware_1.png`, `hardware_2.png` (1400×560 at 1:1, the plate for three key azimuths). Plate v22b of 2026-12-16 (`2dd67095`, gate round 11, GF2): the overhead lip strip at 0.012 (from 0.016), and the lip ring R 201..218 rolls its highlights off under 0.17 (knee 0.12, `cap_lip`; recipe test `the_lip_cap_keeps_the_lip_under_the_static_cap_and_leaves_the_rest`); probe p95 0.037, 0.047 and 0.044, max 0.339; Tools · Asset check Check 7 PASS (changed-region max 0.342 to 0.17–0.22, static max 0.234 to 0.165; the left pod and neck moved by up to 6–9/255, near black). Before it, plate v22 of 2026-12-16 (`945a3550`, round 11, board r11): the crown, its 11 smoked lenses and their bezels leave the recipe and the plate, and nothing else changes; static p95 0.040, 0.048 and 0.046, max 0.342; Tools · Asset check Check 6 PASS (static max 0.234). Before it, plate v19b of 2026-12-15 (`1e293570`, round 10): anti-reflection black-glass windows with fixed strips, smoked lenses in chamfered black chrome bezels, a cooler milky opal under etch v3, the neck joints on the channel wall, the hero sky off the mirror direction, and highlights rolled off under 0.35 (`img::cap_highlights`). Static p95 0.099, 0.112 and 0.112; max 0.342, 0 px over 0.35 (`D:\FH6\dashes\faraday_mandala\review\close20\plate19b_probe.log`). Tools · Asset check: Check 4 (v19) BACK on the lenses and highlights, then the re-check of v19b (`D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`). Each has its `ASSETS.md` row (recipe `faraday_mandala::hardware_scene`, Cycles, seed 0, MIT). The pre-built studio set in `prebuild/` (shared, `manifest.json`).
- Masters: `D:\FH6\dashes\faraday_mandala\masters\hero_faraday_mandala_hardware\beauty_0.png`–`beauty_2.png` (2800×1120, 16-bit, v22b, uncapped; the caps are applied to the runtime). The ComfyUI etch is the untiled patch `masters\comfyui\faraday_mandala_opal_patch.png` (md5 eadb02d2216a…), with its neutral `faraday_mandala_opal_patch_neutral_cf0df8b349ce.png` and the raw SDXL output of seed 73527 (`hero_faraday_mandala_opal_patch_00004_.png`, queued again as `_00005_`; 4096², `texture::make_patch`). The v16–v18 etch (seed 73419, `_00001_` to `_00003_`, neutral `22e39f336cc0`) stays in the same folder; the superseded tiled etches are in `masters\comfyui\rejected\`, named by seed, with a README (finding 49). The earlier plates and the retired frost (seed 73211) are under `masters\`.
- ComfyUI: one asset ships inside the plate: the opal etch (SDXL, seed 73527 since round 10; 73419 before), rendered into the diffuser's roughness, colour and bump. Since v16 it is an untiled patch with no seam repaint, so it has no seam cross or tone step at the centre lines (fix round 6, finding 7).
- Cloud spend: the Blender plates ran on the cloud lane on 2026-11-29 and 2026-12-01: $1.379 over four runs in the pool's spend log (`Dash_Tools\cloud`), two of them stopped by the pod's watchdog. Runpod is closed since 2026-12-08. Every plate from fix round 4 on, v17 included, rendered on the PC's 3070 Ti.
- **The etch's 1,024 px base (asset check A12, 2026-12-22):** `masters\comfyui\hero_faraday_mandala_opal_patch_base_1024.png` on the FH6 drive, made from the job stored in the master's own ComfyUI file with only the upscaler taken out (seed 73527). It matches the master: correlation 0.993, every speck in the same place at 1:1, no shards or grid (`review\r13\a12_etch_base_beside_master.png`). No plate was rendered again. The Project Lead had already waived the picture (2026-12-22 10:49 UTC): the etch keeps its PASS. Tools · Asset check, 11:08 UTC: A12 yes, stage 4 complete, no plate changes (`D:\FH6\orchestrators\tools\asset-checks\faraday_mandala.md`).

## Changes from the real display and from the brief
RESEARCH.md §6, departures 1 to 32, and §11 (superseded lines marked there). In short: the brief's Ø760 dish did not fit the 560 px envelope, so the dish is Ø406 with the gear in its still zone and the rpm and speed in two pods joined to it (departure 15); the 800 rpm wavelength is corrected to 17.44 mm; the cell cap is 22 px (18); the ring is lit only over the rpm arc; the band round the dish is the one rev instrument, with no shift lamps (29: the 11 crown lamps of L3 left in round 11 under Lead · Design's ruling A; only the band's last 9° strobes on the limiter); the diffuser is black acrylic that lights up (v26; the etched opal is gone); one lamp of our own straight above the dish (30), which goes out with the waves (31), and a metal that darkens away from the lit arc (32); the gear change slips the phase (23) and regrows from 0.55 of the radius (24); a numeral that would land on a neck is left out (20).

## Shared places touched
- The dash's folders: `crates/fh6-clusters/src/clusters/faraday_mandala/`, `assets/clusters/faraday_mandala/`, `tools/asset-forge/src/recipes/faraday_mandala.rs`, its goldens, its row in `docs/TELEMETRY_USAGE_MATRIX.md` (with one note line above the table), and `docs/handover-shots/cluster-faraday_mandala-*`.
- Outside them, in `053cbee1` (fix round 4, recorded late, KPR5): `tools/asset-forge/src/hero/texture.rs` (+98 lines: the neutral-texture pass, `neutral_file`, which the opal etch uses) and `tools/asset-forge/src/recipes/bosch_ddu.rs` (−96 lines: its copy of that pass moved into `hero/texture.rs`, with no change to its output).
- Outside them, in `f21e5cbb` (fix round 6, v16): the kit, `crates/fh6-kit/src/paint.rs` (+128 lines: `RingLight::soft` and `RingLight::base`), `crates/fh6-kit/src/painter.rs` and `crates/fh6-kit/src/shaders/shape.wgsl` (the soft edge and the base glow in the ring record), `docs/specs/optics.md` (their text, marked a design model since v17), and `tools/asset-forge/src/hero/texture.rs` (+30 lines: `make_patch`, the untiled SDXL patch the opal etch uses). v17 also corrects `docs/specs/optics.md` S36 (title, and the 4.2° and 30 lamps marked not verified).
- Outside them, in `899b95d0` (gate round 1, v19; G9): `tools/preview-export/src/main.rs` (+47 lines: the parked, idle-dimmed render and its GPU time, request 7).
- Outside them, in round 10 (`3d11b8b7`, `1e293570`): `tools/asset-forge/src/hero/rig.rs` (+12: `Light::fixed`, a light that stays put in the swing passes) and `hero/mod.rs` (the swing turns only lights that are not fixed, with a test); `tools/asset-forge/src/img.rs` (`cap_highlights` and its test, byte for byte the copy on `claude/admiring-cray-fd889f`, so the two merge clean); `docs/design/families/fluid-generative.md` (a FaradayMandala row, G36).
- Not touched, but named here: GitHub's golden run 51107518812 on `c965b8cb` was red for twenty pictures of Gt7CockpitPro, LiquidGlass, TeslaAdas and ValkyrieLmp1. This branch did not change those dashes. All dashes shared one sheet of letters in the test, this dash's numerals moved the others' letters on it, and the sheet was so full that ValkyrieLmp1 lost some. Checked on lavapipe: with `main`'s `shape.wgsl` and with this branch's (the ring light of `f21e5cbb`) all 28 pictures of the four dashes are the same bytes. PR 227 and 233 (`main` `8f974ca6`) give each dash its own letters; the merge `f698fe21` has them.
- One more thing stays between the dashes of a golden run. GitHub's run 51114648072 on `5c97cef8` was red for this dash's own four pictures, which had been drawn with this dash alone: 4 to 13 pixels, one step. After any other dash the bytes are GitHub's (request 17).
- Outside them, with v26: `tools/asset-forge/src/hero/texture.rs` (`restyle_patch`: SDXL paints over a drawing of ours, untiled); `crates/fh6-clusters/src/review.rs` and `tools/preview-export/src/{main,cluster}.rs` (the `pull` run of `--revs-motion`: two seconds in first gear, for the flash audit of whatever moves with the revs).
- Outside them, with v24: a bounce sequence of this branch's own (`preview-export --bounce`, `review::bounce_sequence_frame`). It is gone since the merge of `main` at `ae517d95`: PR 202 brings the same for every dash as `--revs-motion` (`review::revs_bounce_frame`: 3, 5 and 8%, a lift, the top gear). The v24 audit above was made with the old command.
- The shared ledgers (`assets/ASSETS.md`, `assets/assets.json`, `assets/contact-sheet.html`, `assets/forge.lock.json`) are not committed by this thread; the coordinator regenerates them after the merge.

## Requests for shared code
1. The 0.20 static cap against the 4.5:1 / 3:1 blur-gate thresholds for thin static labels (unit, legend, redline): a rule conflict for the coordinator.
2. Done in this branch since v16: `RingLight::soft` (the contours' hard edge).
3. `common/`: `static_ink`, the 60 rpm backlash and the resume guard, which siblings repeat.
4. Unused since v26, for whoever owns the shared prebuilds; nothing is deleted here (KPR7, panel of 2026-12-22, finding 25): all five maps in `assets/clusters/faraday_mandala/prebuild/computed/` (`chrome_matcap.png`, `liquid_metal_env_band.png`, `liquid_metal_studio_env.png`, `mercury_fresnel.png`, `mercury_matcap.png`), and `texture::make_patch` in `tools/asset-forge/src/hero/texture.rs`, which no recipe calls.
5. `CLUSTER_PROMPT.md:246` still says RTX card goldens; the catalog brief cites Edwards & Fauve as 1993 (JFM 278 is 1994); and the catalog's maths row gives λ = 17.91 mm at 800 rpm, which the dispersion relation puts at 17.44 mm (RESEARCH §6, departure 1; re-panel G47).
6. `docs/goldens.md`: the WSL default user changed to a non-root user without cargo, so a golden script exits 0 having written nothing; run as root (`wsl -u root`) or install the toolchain for that user.
7. Done in this branch: `preview-export` draws the parked, dimmed dash too and times it, for every dash (the OOP9 GPU number).
8. `hero/texture.rs`: the 4096 etch master gains a seam cross at x and y 2048 with a tone step between quadrants, plus cross-hatch and fold striations, none of which the raw SDXL 1024 output has (the seam repaint and the 4x-UltraSharp upscale of a flat grain, amplified by the local spread normalisation; v15 panel finding 7). A plain resize or a softer normalisation for flat grains would let the etch pass KPR8 (fix round 5, finding 42).
9. The host: a signal when the OSD closes, so a dash can treat it as a resume (the dyno feed runs at a normal `dt`; finding 53).
10. Request 5's premise: `spec.md:12` says the packet has no cylinder count; it has one since `60c99c9` (unverified offset), with the OSD setting as the fallback.
11. `hero::Scene::render`: a beauty-only option (no data passes) and a copy to the masters folder on a cached render. This recipe carries a private copy for both (`recipes/faraday_mandala.rs` `render()`; v15 panel finding 44).
12. Done on `main` (`8f974ca6`, PR 227 and 233): ValkyrieLmp1's missing and thin gear in the goldens came from the letter sheet that all dashes shared in the test. Each dash now has its own, and a full sheet starts again.
13. `docs/specs/optics.md` S36 (for the kit's owner): the 4.2° slope and Edwards and Fauve's 30 lamps come from summaries and are not verified (marked so in v17); the title is "Patterns and spatiotemporal chaos" (corrected).
14. The host or the OSD: a cockpit-only dash can be picked as the hood style (`bonnet_hud_style` takes any theme), where this dash draws its cockpit plate at 0.68 scale and its unit falls to 16.3 px. The catalog's `views` should limit the hood picker (v16d panel, U10).
15. The house `ShiftLights` releases a lamp over a short fade, so a lamp whose stage drops shows one dimmed frame (v16d panel, U6); a zero release on a stage drop would match real LEDs.
16. The kit's CPU mirror of `RingLight` (`radiance_toward`) (`paint.rs`) clamps `soft` only at 0, while the painter clamps it to π/4 before the GPU sees it (`painter.rs`), so a CPU check of a ring with a wide soft edge differs from the GPU (v17g panel, S5).
17. The golden test (`tests/golden_images.rs`, and line 69 of `docs/goldens.md`): a dash drawn by its name alone does not always give the bytes of the whole set. The cause: the kit's work textures only ever grow (`Renderer::ensure_targets`), and their size goes into the shaders. Project folder organization confirmed it on 2026-12-22 (33 pictures of nine dashes come out different when drawn alone); PR 251 sets the size back before each test (`Kit::reset_work_size`).

## What sibling dashes must know
- A `RingLight` on a metal is scaled by the metal's `env_gain`: divide the ring's radiance by it.
- To make waves on a mirror metal join into a net, put one lamp straight above it: level metal shows the lamp and every slope goes black. A lamp or key off the axis draws contours round each cell, which read as nuts and hooks. Then let the lamp go out with the waves, or the metal flashes as they lie down.
- A mix of the shift orange and its bright middle in linear light is salmon, near the alarm red. Give the band a stop of its own between them, along the orange's hue (`band_across`).
- `Tween::new` starts finished; `Painter::number` returns the full field rect (right-align a unit to `field.max.x`, or it jumps when the digit count changes).
- A gear change on a standing-wave surface: slip every wave's phase by π over about 80 ms at full height (a flip through flat reads as the dish going dark), and regrow the new pattern from part way in (0.55 of the radius), not the rim, behind shade that clears (still metal under a lamp overhead is bright); replay nothing on resume (`dt ≥ 0.09`, or the host's resume signal once it exists).
- A dash that changes a large area on the limiter keys it on `Signals::limiter_held` and keeps only the strobe on `on_limiter`; hold its rev digits and band length too, or a deep bounce still moves them. Audit it with `preview-export --cluster <Name> --revs-motion` and `flash` over its `bounce` run, once for each limiter style.
- Before a golden run in WSL, check `cargo` is on the path of the user the script runs as.

## Live bench
### v26 (code `f698fe21`)
The bench ran on 2026-12-22 from 17:09 UTC on the RTX 3070 Ti with nothing else on the card (`gpu-lock run --alone`), the dash and the scaffold back to back (`bench48.log`). The processor was 99 to 100% busy with other chats' builds, which the lock does not stop.
- Binaries: a local build of exactly `f698fe21` (`build48.log`, `app47.txt`): `FH6_WheelDash` SHA256 `6438cbaed54246b6…`, `mock-udp` `fd98cb05f49a3086…`.
- Command: `FH6_WheelDash --demo --cluster <Name> --stats --bench-seconds 60`, with `mock-udp` at 60 Hz. The scaffold is AbyssalShearBloom.
- Reports: `D:\FH6\dashes\faraday_mandala\review\r13\v26\live_bench_{dash,scaffold}[_parked]_v26.md`.

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | `draw` p50 | `present` p50 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|---|
| FaradayMandala, `bmw_m4_cs` | 4367 | 7.0 / 26.0 | 1.372 / 2.143 | 0.079 | 0.416 | 1.436 / 3.538 |
| Scaffold, `bmw_m4_cs` | 4328 | 3.0 / 21.0 | 1.274 / 1.751 | 0.089 | 0.415 | 1.334 / 3.174 |
| FaradayMandala, `parked` | 3529 | 3.7 / 22.9 | 1.136 / 1.698 (dimmed 1.128 / 1.780) | 0.073 | 0.396 | 1.121 / 1.556 |
| Scaffold, `parked` | 3110 | 2.9 / 20.6 | 1.238 / 28.701 (dimmed 1.111 / 64.365) | 0.086 | 0.403 | 1.299 / 62.772 |

The parked scaffold run was disturbed by those builds (p99 28.7 ms), so its pair does not count.

**A calmer run** from 16:23 UTC, on `b09f8fcd` (`first_bench_b09f8fcd\`): the same drawing code before `main`'s new letter sheet came in, every picture byte for byte the same, the processor 31 to 69% busy.

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | `draw` p50 | `present` p50 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|---|
| FaradayMandala, `bmw_m4_cs` | 4931 | 7.0 / 26.0 | 0.936 / 1.811 | 0.053 | 0.277 | 0.937 / 3.091 |
| Scaffold, `bmw_m4_cs` | 5158 | 3.0 / 21.0 | 0.942 / 1.627 | 0.071 | 0.299 | 0.973 / 3.056 |
| FaradayMandala, `parked` | 3561 | 3.4 / 22.6 | 1.114 / 1.637 (dimmed 1.108 / 1.565) | 0.073 | 0.387 | 1.107 / 1.530 |
| Scaffold, `parked` | 4522 | 2.6 / 18.3 | 1.103 / 1.577 (dimmed 1.070 / 1.443) | 0.084 | 0.374 | 1.149 / 2.927 |

**The dash's own share** (p50, the dash minus the scaffold); the limit is 0.3 ms:
- driving: 0.098 ms on `f698fe21`, −0.006 in the calmer run (`a759b444`, the last code of v26, differs from it by `SHIFT_LEVEL` and tests);
- parked: 0.011 ms in the calmer run;
- dimmed frames: 0.038 ms in the calmer run.

**The app's p99** is over 1 ms in all eight runs, the scaffold's included: a host matter, as before. **Receive → present p99** is under one display frame (8.33 ms) in all but the disturbed run.

**GPU per state** (`preview-export` of `f698fe21`, in the same hold):
- 01, 02, 03 and 04: 0.143, 0.279, 0.176 and 0.372 ms;
- held shift and limiter: 0.289 and 0.176 ms;
- parked and dimmed: 0.177 ms;
- the sequence: p50 0.287 and p99 0.293 ms.

### v22e (final code `1a07ab67`, gate round 11)
The bench ran on 2026-12-16 from 13:27 UTC, on the RTX 3070 Ti under gpu-lock's local lane, with the dash and the scaffold back to back (`bench33.log`).
- Binaries: built from `19221995` plus the v22e change to `mod.rs` and `tests.rs`, which was then committed unchanged as `1a07ab67`. The build was the step before the workspace gate (`wsgate33.log`).
- Command: `FH6_WheelDash --demo --cluster <Name> --stats --bench-seconds 60`, with `mock-udp` at 60 Hz.
- The scaffold is AbyssalShearBloom.
- Reports: `mockups/FaradayMandala/live_bench_{dash,scaffold}_x33.md` and `live_bench_{dash,scaffold}_parked_x33.md`, copied to `D:\FH6\dashes\faraday_mandala\review\r11\`.

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | `draw` p50 | `present` p50 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|---|
| FaradayMandala, `bmw_m4_cs` | 5037 | 6.9 / 14.9 | 1.144 / 1.651 | 0.043 | 0.356 | 1.168 / 4.214 |
| Scaffold, `bmw_m4_cs` | 4929 | 3.0 / 11.0 | 1.204 / 1.660 | 0.059 | 0.414 | 1.273 / 3.736 |
| FaradayMandala, `parked` | 3562 | 3.3 / 11.6 | 0.853 / 1.453 (dimmed 0.745 / 1.183) | 0.033 | 0.298 | 0.804 / 1.242 |
| Scaffold, `parked` | 4673 | 2.7 / 8.9 | 0.970 / 1.378 (dimmed 0.795 / 1.213) | 0.053 | 0.331 | 0.939 / 3.399 |

**The dash's own share** (p50, the dash minus the scaffold), each under 0.3 ms:
- driving: −0.060 ms;
- parked: −0.117 ms;
- dimmed frames: −0.050 ms.

On a parked car the dash now records 3.3 passes against the scaffold's 2.7 (it was 7.0, see "Gate round 11 fixes", GF3). The host ran about as fast as at `74266e44` (the scaffold's driving p50 1.204 ms against 1.190 ms). The negative shares are within the host's run-to-run spread: they show only that the dash costs the host no more than the scaffold does.

**The app's p99** is over 1 ms in all four runs, the scaffold's included (1.660 ms driving): a host matter, reported to the coordinator as before.

**Receive → present p99** is under one display frame (8.33 ms) in every run.

**Gate round 11's benches of the same code before v22e** (`D:\FH6\dashes\faraday_mandala\review\r11\`):
- `bench25` at `74266e44`: shares of 0.098, 0.160 and 0.365 ms (dimmed).
- `bench29` at `19221995`, back to back: dimmed shares of 0.398 and 0.350 ms.
- `bench30`, packets at 240 Hz: 0.365 and 0.377 ms.

**GPU per state** (preview-export, `rm28.log`; v22e renders the same pictures):
- 01, 02, 03 and 04: 0.236, 0.257, 0.254 and 0.338 ms;
- held shift and limiter: 0.265 and 0.254 ms;
- parked and dimmed: 0.273 ms;
- sequence: p50 0.266 ms, p99 0.269 ms;
- no-assets sequence: p50 0.220 ms.

### Earlier builds

- v19c (`eb0fbee2`): shares of 0.039, 0.100 and 0.139 ms, in "Gate round 1 fixes (v19 …)".

The v18e bench ran on 2026-12-15 from about 16:00 to 16:05 UTC, at head `1f9a75f1` (code `0c406184`, merged with `origin/main` at `b8008173`, plus the goldens). The binaries were built at that head by the merge gate's last step (`close18\wsgate18.log`).
- The runs were on the RTX 3070 Ti, under gpu-lock's local lane.
- Command: `FH6_WheelDash --demo --cluster <Name> --stats --bench-seconds 60`, with `mock-udp` at 60 Hz.
- The scaffold is AbyssalShearBloom (a ☐ row).
- Reports: `mockups/FaradayMandala/live_bench_*.md`, copied to `D:\FH6\dashes\faraday_mandala\review\close18\`.

| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | `draw` p50 | `present` p50 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|---|
| FaradayMandala, `bmw_m4_cs` | 5067 | 7.0 / 15.0 | 1.148 / 1.764 | 0.046 | 0.356 | 1.206 / 3.887 (2437 packets) |
| Scaffold, `bmw_m4_cs` | 5417 | 3.0 / 11.0 | 0.864 / 1.466 | 0.042 | 0.287 | 0.895 / 3.842 |
| FaradayMandala, `parked` | 3456 | 7.0 / 15.4 | 0.866 / 1.428 (dimmed 0.832 / 1.299) | 0.031 | 0.276 | 0.900 / 1.458 |
| Scaffold, `parked` | 5014 | 2.6 / 8.2 | 0.740 / 1.204 (dimmed 0.720 / 1.208) | 0.039 | 0.259 | 0.783 / 2.322 |

**The dash's own share** (p50, the dash minus the scaffold), each under 0.3 ms:
- driving: 0.284 ms;
- parked: 0.126 ms;
- dimmed frames: 0.112 ms.

The driving share is close to the limit and four times v17g's. The dash's `draw` row is 0.004 ms over the scaffold's, and `present` 0.069 ms over it; the rest is in the host's part of the frame. The whole host ran slower than at v17g (the scaffold's p50 0.864 ms against 0.673), with other threads' builds on the PC. Reported, not fixed.

**The app's p99** is over 1 ms in all four runs, the scaffold's included (1.466 ms driving): a host matter, reported to the coordinator as before. The dash's parked run presented at 58 fps, as at v17g.

**Receive → present p99** is under one display frame (8.33 ms) in every run.

**Earlier benches:**
- `08dc7eda` (v17g): shares of 0.066, 0.049 and 0.082 ms.
- `3089a760` (v16c): shares of 0.048, 0.079 and 0.126 ms.
- `f2d5097a` (v16b): shares of 0.018, 0.062 and 0.084 ms.

**GPU per state** (preview-export at v18e, `0c406184`):
- 01, 02, 03 and 04: 0.227, 0.251, 0.260 and 0.335 ms;
- held shift and limiter: 0.260 and 0.261 ms;
- sequence: p50 0.257 ms, p99 0.261 ms.

## Work log
- **Paused (usage staggering, coordinator and design staffing).** Stopped after the cold reviewer's run at the direction check. Head ac39f6b. Nothing queued on any GPU lane; Penpot copy released; the six panel seats were stopped before answering, so the direction-check panel has not run.
- **Next step on resume:** (1) check that the `redline arc (shift rpm to max)` shape landed on the 4 Penpot boards (sent through penpot-2 under load) and add a notes line; (2) the code fixes listed under "Cold reviewer" above: key light at 66° with `KEY_SHARE` 0.2 and a dimmer ring, the arc colour from the held rpm against `shift_rpm`, the redline arc R 247; (3) re-render under gpu-lock and re-measure; (4) run the six-lead panel and its checker at the direction check and post `DIRECTION CHECK FaradayMandala`. Cargo only in Group B windows (:10–:19, :40–:49 UTC), `CARGO_BUILD_JOBS=2`, target `E:\fh6-targets\slot-3`.
- **Paused again (coordinator: TJX "Back to 3").** Done since the last pause: merged origin/main (0438ec9, logo-zone fix and weather); the redline arc is on all four Penpot boards and the notes board has the decisions; the three cold-reviewer code fixes are in `mod.rs` (key light 66° at share 0.2 with the ring at 0.8, the arc colour from the held rpm against `shift_rpm`, the redline arc R 247) but are **not built or rendered yet** (committed as work in progress).
- **Resumed 2026-12-01 (TJX "Resume 1 per merge").** Merged origin/main 421334e3; the fixes built and tested (17 passed, clippy clean); v6 and v7 rendered (above). Penpot writers answered 500 on the client connection, so the ring-gain fix (a level, not a layout change) went ahead of its board note; the note ("Light levels (direction check, 2026-12-01)") went onto the notes board once the writers connected again (penpot-1, 15:2x UTC).
- **(Earlier) next step on resume:** in a cargo window, build and run `cargo test -p fh6-clusters --lib faraday_mandala` and clippy, render on the RTX card under gpu-lock, re-measure (glance, flash, static, stretch), then the six-lead panel at the direction check. Goldens: cloud lavapipe only (PR #76); write none on the card.
- **Fix round 1 built (2026-12-01).** v8 code (`6145b007`), v9 assets (`15b6569b`; plate re-rendered on the cloud lane, ComfyUI frost retired), v10 levels (`49784557`); merged `origin/main` (`5c60bdbe`). Measurements in `mockups/FaradayMandala/review/v9/` and `v10/`. The shared ledgers asset-forge rewrote are set aside in the stash entry `faraday-slot3-shared-ledgers-2026-12-01`, never committed (the coordinator regenerates them).
- **Next step:** the merge gate's tests on the merged head, goldens on WSL lavapipe (written once, checked twice), `dash_gates`, the live bench against a scaffold dash (active and parked/dimmed), the product page, the handover's remaining sections, then the closing review and a new six-lead panel.
