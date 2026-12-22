# HANDOVER: PaganiHorologerie (build #34, Hypercar, Classic Analog, recreation of the Pagani Utopia cluster)

Thread `Build PaganiHorologerie dash`, branch `claude/laughing-goldwasser-e3ac26`, PR #134. Opened on 2026-12-15; the R1 gate at `182a5b4d` came back NOT READY, and this head carries its fixes (2026-12-16). The restart of 2026-12-22 rebuilds the plate and the code on board v4.0, so the closing review below is open again: its answers are those of the R1 fixes on plate v6.1 and are given anew on plate v7. The heading `## Closing review` returns with them, and `## Review panel` after orch-hypercar runs the panel (root `AGENTS.md` rule 12, `review_panel_gate`).

## State

| Item | State on 2026-12-16 |
|---|---|
| Board | v3 (R0 PASS, Lead · Design, `D:\FH6\dashes\pagani_horologerie\boards\v3_review_orch-reviewers\FINDINGS.md`), v3.1 (OIL becomes TORQUE, the mode label is removed), v3.2 (RL13 (c)), v3.3 and v3.4 (the R1 fixes; IDs in `README.md`), v3.5 (Lead · Design R3 and gate round 2) |
| Board order | Stated plainly (gate round 2, R8): board v3.4 was drawn **after** the R1 code. Its file times show the code's renders first; the board recorded what the code already did, so the R1 round did not follow "board first". Board v3.5 was drawn and posted (P1, 08:08 UTC) before any of this round's code or plate v6. |
| Plate | v3 BACK; v4.2 (`7a9593c0`) PASS at Tools · Asset check (Check 2) and Lead · Design's stage-4 look (`plates_v42_stage4_review_orch-reviewers\FINDINGS.md`); v4.3 BACK (Check 3: the disc's grooves crossed the porthole with a hard chord); **v5.1** (`b17d3a80`) PASS at Tools · Asset check (Check 4, 2026-12-16: the porthole bored through the face and cone, a flat dark floor at face level, a polished ring with a key-side shadow; plate static 0.061, max 0.197), in at `d63b679b`. The floor is a flat dark fill: its bead grain is under one 8-bit code, so no bead-blast texture is claimed |
| Sprites | v5.2 (`cdf3c1f0`) PASS at Tools · Asset check (Check 5): the hub as its own sprite, a blade-only needle, the ring-lit crown wheel |
| Code | first build on plate v4.2 (`67fa1333`, `4a0bd4fb`); RL13 option (c) (`fdf982dd`); plate v5.1 and the sweep fix (`d63b679b`); the R1 fixes (`68e9eb50` and this head) |
| Goldens | 4, on WSL lavapipe on the R1-fix build (2026-12-16): written twice (byte-identical), checked twice; they replace the v5.1 set of `182a5b4d` |

## Exit criteria

The Done rule of `CATALOG.md` on `origin/main`; `CLUSTER_PROMPT.md` "Exit criteria". Not yet met.

## What was built

- `geom.rs`: the zone table from board v3 (`gen4.mjs`), in board px with the plate origin `(-720, -320)` from the anchor; tests check it against `*.layers.json` and the envelope.
- `scale.rs`: the 270° rev scale from −135°, ending one step above the live limiter (RL15, RL16); the speed scale (0–360 km/h step 40, 0–240 mph step 30); the live red zone.
- `stages.rs`: the four rev stages on Signals (rest, build-up from 0.85 × shift, steady shift, strobing limiter), the ring's level, the drum lip, the hub lamp and the board v3.1 look per stage (`Look`, `Hue`).
- `drum.rs`: the gear drum (R, N, 1–10), rolling one place on a change.
- `porthole.rs`: the porthole wheels geared 28:30 (tach) and 48:30 (speed), still when the needle is still, fading before they alias.
- `readout.rs`: the six screen figures (BOOST, TORQUE, POWER; FUEL, TYRES, TRIP) in both unit systems, refreshed four times a second; TYRES and TRIP become LAT G and LONG G when the game sends neither, and a figure too wide for its column shrinks (board v3.3).
- `needles.rs`: the needle springs with feed-forward and the first-race-start sweep (350 ms up, 300 ms down), run only on an observed `race_on` false → true after launch: a dash built while racing (a rebuild, the OSD, a review still) takes the car as it is, as RetroCyber's boot and PorscheAnalog's panel finding 1.
- `hardware.rs`: the plate and the needle, crown-wheel and bridge sprites, three keys each, loaded once and cross-faded by the virtual light; a test checks every ledger file's PNG size.
- `draw.rs`: the plate (or the procedural plate), the screen (drum, lip and six figures), the tach (red zone from the live shift, the chapter-ring fill, ticks and numerals per car, the porthole, the needle and the hub lamp), the speedometer, and the logo zone (the car's brand or the custom name). A crown wheel that spins too fast for its teeth blurs round its own axis from a smoothed speed ([`porthole::teeth`], [`porthole::spread`]).
- `docs/TELEMETRY_USAGE_MATRIX.md`: the row reads `rpm`, `max_rpm`, `gear`, `speed`, `g_lat`, `g_long`, `power`, `boost`, `tyre_temp`, `fuel`, `race_progress` (dash_gates G2/G3).
- Still open: the `config.extra` options (bezel and dial-centre finish, porthole), the knurl specular cap (v4.3 bakes the cap), the product page review.

## Verification output

Plate v5.1 with RL13 (c) and the sweep fix (2026-12-16), on the RTX 3070 Ti through `gpu-lock`:

```
01_idle            0.147 ms GPU   11 draws   169 instances
02_mid_cruise      0.255 ms GPU   18 draws   179 instances
03_redline_strobe  0.258 ms GPU   18 draws   188 instances
04_drift_braking   0.255 ms GPU   18 draws   178 instances
h1_shift_held      0.255 ms GPU   18 draws   184 instances
h2_limiter_held    0.257 ms GPU   18 draws   188 instances
sequence: 60 frames, GPU p50 0.256 ms, p99 0.258 ms
```

Flash audit on v5.1: `visual-review flash mockups/PaganiHorologerie/sequence --frames 30-41` and `held_sequence --frames 45-72` (28-frame limiter hold) both yes: tallest flashing part 21 px (≤ 42), worst 10° field 406 and 443 of 21,526 px², red flash 1 and 2 px at 30 Hz at 4K (1585, 1938), the needle bouncing over the red zone.

First build (2026-12-15), on plate v4.2:

```
01_idle            0.146 ms GPU    9 draws   169 instances
02_mid_cruise      0.251 ms GPU   14 draws   177 instances
03_redline_strobe  0.258 ms GPU   18 draws   186 instances
04_drift_braking   0.252 ms GPU   16 draws   177 instances
h1_shift_held      0.255 ms GPU   18 draws   184 instances
h2_limiter_held    0.257 ms GPU   18 draws   185 instances
sequence: 60 frames, GPU p50 0.255 ms, p99 0.258 ms
```

Goldens on plate v5.1 (2026-12-16): written twice on WSL lavapipe with the same SHA-256 for all four PNGs (`sha256sum -c` OK), then `Check` twice (`1 passed` each, no `.actual.png`). Goldens on plate v4.2: `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, then `Check` twice (1 passed each, no `.actual.png`), then a second write whose SHA-256 matched the first for all four PNGs. `cargo test -p fh6-clusters` (Windows): every suite passed, dash_gates 10/10.

Workspace gate on plate v5.1 (2026-12-16, head after `d63b679b` with the new goldens): `cargo check --workspace --all-targets` rc 0; `cargo test --workspace` rc 0, no failure (fh6-clusters lib 461 passed); `cargo clippy --workspace --all-targets -- -D warnings` rc 0; `cargo fmt --all -- --check` rc 0; `cargo test -p fh6-clusters --test dash_gates` 10 passed.

R1 fixes (2026-12-16, plate v5.1, sprites v5.2, board v3.4), on the RTX 3070 Ti through `gpu-lock` (`mockups/PaganiHorologerie/index.html`):

```
01_idle            0.158 ms GPU
02_mid_cruise      0.265 ms GPU
03_redline_strobe  0.269 ms GPU
04_drift_braking   0.267 ms GPU
h1_shift_held      0.267 ms GPU
h2_limiter_held    0.269 ms GPU
sequence: 60 frames, GPU p50 0.282 ms, p99 0.296 ms (budget 0.5 ms)
```

Goldens (WSL lavapipe, `D:\FH6\dashes\pagani_horologerie\review\goldens_2026-12-16_v34.log`): `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))` twice, each `1 passed`; the two writes' SHA-256 `byte-identical` (01 `ee6242fb…`, 02 `7a3e8d5c…`, 03 `e57e5761…`, 04 `c3613c29…`); then `Check on llvmpipe` twice, each `1 passed`; `sha256sum -c` OK for all four. No `.actual.png`. The local Vulkan switch was reverted (`git checkout -- Cargo.toml Cargo.lock crates/fh6-gpu/src/context.rs`) and never committed.

Live bench (60 s each, `mock-udp --rate-hz 60`, `FH6_WheelDash --demo --cluster <Name> --stats --bench-seconds 60`, one `gpu-lock` run, every exit 0, no error or panic in the logs; reports `mockups/PaganiHorologerie/live_bench*.md`):

| Run | Frames | Receive → present p50 / p99 | CPU per frame p50 / p99 | draw p50 |
|---|---|---|---|---|
| PaganiHorologerie, `bmw_m4_cs` | 5730 (95.5 fps) | 0.740 / 2.680 ms | 0.702 / 1.276 ms | 0.044 ms |
| Scaffold CarplayIsland (catalog row 18, ☐), `bmw_m4_cs` | 5272 (87.9 fps) | 0.833 / 2.814 ms | 0.763 / 1.274 ms | 0.039 ms |
| PaganiHorologerie, `parked` (idle 800 rpm) | 5522 (92.0 fps) | 0.743 / 2.445 ms | 0.739 / 1.123 ms | 0.049 ms |

The dash's own CPU share is 0.702 − 0.763 = −0.061 ms p50 (under 0.3 ms; the scaffold run was the slower of the two, so the share is within the noise). The app's p99 is over 1 ms in both the dash run and the scaffold run, so it is the host, not this dash; it is reported to orch-hypercar, and no shared code was edited.

Workspace gate on this head (2026-12-16, through the `gpu-lock` build lane, `CARGO_BUILD_JOBS=4`): `cargo fmt --all -- --check` rc 0 (after rustfmt restored CRLF in `draw.rs`, `mod.rs` and `stages.rs`; no content change); `cargo check --workspace --all-targets` `Finished`, rc 0; `cargo clippy --workspace --all-targets -- -D warnings` `Finished`, rc 0; `cargo test -p fh6-clusters --test dash_gates`: the first run failed G2 (`PaganiHorologerie: change the frame but are not listed: g_long`, the LONG G fallback), `docs/TELEMETRY_USAGE_MATRIX.md` row 138 now lists `g_long`, rerun `test result: ok. 10 passed; 0 failed`; `cargo test -p fh6-clusters --lib pagani_horologerie` twice, `44 passed` each; `cargo test --workspace` (rerun in full after the matrix fix): rc 0, 50 `test result: ok` lines, 1,558 passed, 0 failed.

## Visuals

In `docs/handover-shots/`: `cluster-pagani_horologerie-before-after.png` (goldens at `182a5b4d` against this head, 02 and 03), `cluster-pagani_horologerie-states.png` (the four new goldens), `cluster-pagani_horologerie-board-vs-render.png` (board v3.4 02 against the render) and `cluster-pagani_horologerie-rev-stages-squint.png` (rest, build-up, limiter tip on and off in the squint view). The 60-frame sequence and the held sequences are in `mockups/PaganiHorologerie/sequence/` and `held_sequence/`.

## Direction check

Run at the R1 fixes (2026-12-16, plate v5.1, sprites v5.2, board v3.3), with the fh6-visual-review method.

### Frozen expectations (written 2026-12-16 01:50 UTC, before this round's cold look; not edited after)

Honest note: while checking the code against board v3.3 I had already seen `02_mid_cruise_crop.png` of this build beside the board (`mockups/PaganiHorologerie/review/v33_vs_render_02.png`), so the cold look below is of the cockpit composite, mirror and luminance view, not a first sight of the build.

- **Rank order:** 1 the gear on the drum; 2 the rev indication in the tach's chapter ring (build-up, shift, limiter tip); 3 the tach needle; 4 the speed needle; 5 the screen figures; 6 the porthole mechanisms; 7 the plate, rims, plaques and labels.
- **Feature inventory and tolerances** (RESEARCH.md 1.1 plus the logged departures):
  - F1 two analogue main dials at the edges, the screen between, rev counter LEFT, speed RIGHT (R4, R5): exact.
  - F2 one porthole low in each dial with a toothed wheel that turns (R2): position within 10 px of 6 o'clock, wheel visibly toothed at the full frame.
  - F3 dark chapter ring with cream-white numerals and ticks, red sector at the top of the rev range (R5, R6): red sector from the live shift rpm to the limiter (RL15), printed red only from the shift (RL18).
  - F4 rev scale 270° from 7:30 to 4:30, one step above the live limiter (logged departure from about 240°): needle angle at the limiter within 1° of `Scale::angle`.
  - F5 slim silver-white needles from a domed hub, resting near 7:30 (R7): needle within 1° of the data at rest.
  - F6 PAGANI-style plaque on each cone carrying the unit (board v3.3): text inside the oval.
  - F7 machined-aluminium crescent binnacle with a brow over the screen and a wordmark plaque under it (R3, R12): crescent silhouette as ref_01; satin finish and clous faces are logged departures under Lead · Design's ruling.
  - F8 the screen: black, sparse cyan and yellow figures, no speed figure (R9, board v3.1): gear drum centred.
  - F9 night lighting cool white (R11): print cream #D9CDB4 (board), no lavender rim (logged).
- **Key frames:** data at the limiter from frame 29 or 30; tip strobe 30-41; gear change at 42; the new gear readable on frame 42 or 43 and settled by 48.
- **Blur levels:** `glance` defaults (960x540, sigma 1.5) and its squint view; the coarse sheet with `--blur 6`.
- **TJX's rejection patterns to check:** (a) nothing like the real car's display; (b) faint textures on vector shapes, materials only at 2x; (c) one slab with blobs stuck on, or a backing panel the real display lacks; (d) flat modern widgets, not the "2027 future" bar; (e) murky or frosted glass (no glass here: NOT ASSESSED).

### Cold look (`review/cold_cockpit.png`, `cold_mirror.png`, `02_mid_cruise_cockpit_cvd_sheet.png`; written before reopening the notes, spec, board or references)

1. A mid-grey binnacle with a double-lobed outline holds two round dials at its ends and a raised black rectangular screen between them, with a small oval plaque under the screen and a round black button at the lower left.
2. The eye goes first to the large white 4 in the screen's centre, then the left dial's needle, then the right dial's needle at the top, then the cyan figures.
3. Readable values: gear 4 with 3 above and 5 below in a dimmer grey; the left needle near 5 on a 0 to 9 scale marked ×1000; the right needle at 120 on a 0 to 240 scale marked mph; BOOST 5.6 psi, TORQUE 105 lb-ft, POWER 104 hp, LAT G 0.18 g, LONG G 0.08 g.
4. Colours: cream numerals and ticks, cyan figures on the left, yellow on the right, a small red mark at the left dial's 9, a white gear and needles, blue dots on the porthole bridges.
5. The knurled outer bezels, the domed hubs and the porthole wheels show highlights; the pyramid-patterned chapter faces and the turned cones show shading and fine circular lines.
6. The plate between the dials is an even mid-grey with a soft lighter top edge; at this size it shows little texture.
7. In the luminance view the gear is the brightest mass, then the numerals and figures; the red mark merges into the grey.
8. Mirrored, the layout is nearly symmetric; only the button, the screen's two columns and the dials' scales change sides.

**Failure first.** The likeliest rejection: the binnacle reads as one even grey slab with two dials set in it, not the Utopia's bright machined crescent, and the pyramid dial faces are not the Utopia's plain chapter ring. Checked against the named rejections:
- (a) nothing like the real display: the arrangement matches ref_01 (tach left, speed right, screen between, portholes at 6 o'clock), and the surface finishes do not (gate crops `r1_gate_182a5b4d/r3_r9_parity/ahp_ref_1to1.png`). The finishes are with Lead · Design (logged).
- (b) faint textures: the plate's satin and the cones' turning read at 1:1 (`cold_cockpit.png`); the plate reads as flat grey at the full frame (line 6 above). Finding.
- (c) one slab with blobs: the plate is one part, as the real binnacle is, but its flat even tone is a risk. Finding, the same as (b).
- (d) flat modern widgets: no; the dials are rendered hardware with turning wheels.
- (e) glass: NOT ASSESSED, the dash has no glass.

### Cold reviewer (`cold-reviewer` agent, fresh context, once; packet `mockups/blind/7316/`: A.png and glance_01-08 with the logo plaque masked at cockpit -95,120,190,68, R1 = ref_01, R2 = ref_02; key `mockups/PaganiHorologerie/review/blind_key_7316.txt`)

- Q1 (one look at A.png): it noticed first "the big '4' in the centre", second the two textured round dials, third the cyan and yellow number columns. It read the display as a driver's cluster for engine speed, road speed, gear, boost, torque, power and G.
- Q2: "I don't know."
- Q3 (blind read, against the key): gear right on 8 of 8 frames; speed read from the needle only (no digital speed), to about 5 to 10 mph, not to within 1; rpm zone right on 5 frames, "high or limiter, don't know which" on the two limiter frames (03, 04), and "mid, close to high" for 04_drift_braking (key: high, 82%).
- Q4: layout "Same" against R1 and R2 in both orders; it added that the photos' faces are light silver and the housing is bright machined metal.
- Q5 findings, each recorded:
  1. Housing one even mid-grey, "flat and plasticky" beside the photos. **Not fixed**: the crescent's finish is one of the recreation gaps with Lead · Design (RESEARCH departures); the plate is not changed on this branch.
  2. Black pyramid dial faces, not the photos' light silver. **Not fixed**: the same ruling (clous faces, dark cones).
  3. The screen's cyan and yellow figures look like a generic widget next to the cream dials. **Not fixed**: the Utopia's screen colours (board v3.1, ref_01); logged.
  4. ×1000 and mph plaques small and crossed by the tach needle. **Not fixed, by design**: the units are engraved labels, not readouts (13 px at 0.7, board v3.3), and the needle turns over the cone as on the real dial.
  5. Cluster small in the frame, the figures and numerals hard to read in one look. **Fixed in part**: the numerals and labels now pass the 4.5:1 blur gate (below); the cluster's size is the catalog's cockpit envelope.
  6. No digital speed. **Not fixed, by design**: the one-speed ruling of the v2 review (the needle is the one speed readout).
  7. The drum's clipped neighbours read as stray marks ("2" as "<", "R" as "K"). **Fixed** (code, recorded in board v3.4 afterwards; see "Board order" in `## State`): whole glyphs at a 102 px pitch, the cylinder fading over the outer 8% (`review/drum_v34.png`).
  8. The red arc thin and late; nothing lit at 7,300 rpm. **Not fixed**: the build-up starts at the tokens' stage2 × the shift rpm (RL spec, R1 gate RL lines yes); 7,100 rpm on the 8,700 rpm review car is below it.
  9. The limiter mark is a small red tick past 9. **Not fixed, by design**: the red zone runs from the live shift rpm (RL15); on the review car it is short.
  10. LAT G 0.12 g at idle in the sequence and 0.00 in the idle state. **Explained by data**: the review sequence holds lateral G at 0.12 g.

### Measurements

- **Blur gate** (`glance`, cockpit composites, zones gear -80,-160,160,160; tach numeral -570,-90,60,50; speed numeral 318,-56,70,56; label -196,-248,100,38; figure -196,-216,96,42): before the fix the tach numerals were 3.1 to 3.2:1, the speed numerals 3.5 to 3.6:1 and the labels 3.1:1. Board v3.4 and the code changed the print to #E8DEC8, the numerals to Bold at 0.22 R (tach) and 0.15 R (speed), and the labels to Bold 22 px at full cream. After: gear 14.9 to 16.5:1, tach numerals 5.0 to 5.2:1, speed numerals 5.3 to 5.6:1, labels 5.4:1, figures 4.6 to 5.0:1: yes in all four states (`review/<state>_cockpit_glance_zones.png`).
- **Static** (four states and the sequence): static structure p95 at or under 0.2: yes; static parts dimmer than the live data: yes. The areas over the cap are the screen's row labels and units (areas 1 to 17, 0.62 to 0.74, each at most 852 px), lit print on the TFT at the brightness the blur gate needs, which the app's OLED care dims at idle and orbits; area 18 is 2 px of a speedometer tick at 0.214.
- **Stretch** (02): 0 px not off outside the envelope plus 40 px: yes.
- **Flash**: limiter 30-41 and held 45-72, tallest 21 px, worst field 656 px² of 21,526: yes.
- **Board against render**: `review/v34_vs_render_02.png` (board v3.4, Penpot page `07 · PaganiHorologerie`, row y 16200 and 18600).

### DC answers

- V1 yes, with the note above. V2 yes. V3 yes. V4 yes (gear first). V6 yes after the fix. V10 yes: in the squint views the gear outlasts the figures, numerals and plate. V13 **no**: "I don't know" (unprompted, logo masked). V14 yes for layout, geometry and colour, with the logged departures (RESEARCH.md). V15 yes for the masses and their arrangement, the same in both orders; the light differs (silver faces and crescent on the car, dark here; logged). V16 yes (`v34_vs_render_02.png`; the render is richer than the board, which uses the same plate). V17 **no** for the crescent: it reads as plain grey plastic at the full frame (cold reviewer item 1); the dials, bezels, hubs and wheels read as metal. V19 NOT ASSESSED (no glass). V20 yes.

**Decision: go with changes.** The fixable noes are fixed: the blur gate, and the drum neighbours (board v3.4, then code). V13 and V17 are noes about the plate's finishes, which are the recreation gaps that orch-hypercar sent to Lead · Design. The plate is not changed on this branch until Lead · Design rules, and the two noes are reported here.

## Visual review

At the R1 fixes (2026-12-16), on the build with plate v5.1, sprites v5.2 and board v3.4. Evidence is under `mockups/PaganiHorologerie/review/` unless named otherwise; the direction check above has the commands and numbers.

**A. Process**
- V1 yes: the expectations were frozen before the cold look, with the note that I had already seen one board-against-render sheet.
- V2 yes: cold description of `cold_cockpit.png`, `cold_mirror.png` and `02_mid_cruise_cockpit_cvd_sheet.png`, then the failure first, checked against (a) to (e).
- V3 yes: one `cold-reviewer` run on `mockups/blind/7316/`, logo masked. Each of its 10 findings is recorded as fixed, not fixed or explained.

**B. Glance and legibility**
- V4 yes: "the big '4' in the centre" first.
- V5 **no** (one run, cannot be rerun): the gear was right on 8 of 8 frames. The speed was read only from the needle (no digital speed, by the one-speed ruling), so not to within 1. The rpm zone was right on 5 of 8: "high or limiter, don't know which" on frames 03 and 04, and "mid, close to high" on 05 (key: high). What changed: nothing for the speed (ruling); the limiter look is the tip strobe and the red lip, which a still shows in one phase only.
- V6 yes after the fix: gear 14.9 to 16.5:1; tach numerals 5.0 to 5.2:1; speed numerals 5.3 to 5.6:1; labels 5.4:1; figures 4.6 to 5.0:1 (`<state>_cockpit_glance_zones.png`).
- V7 yes: squint views of the tach and drum, `v7_squint_tach.png` (sequence frames 22 rest at 6,812 rpm, 25 build-up at 7,985, 28 and 30 limiter, 33 limiter tip off). Build-up adds a cream band along the ring's top end (9 px at 0.85; at the R1 gate it differed from rest by dL 0.086 only). The shift (`h1_shift_held`) fills the ring warm and lights the hub lamp. The limiter turns the sector and the drum lip red. The limiter's on and off frames differ only at the white tip (on at 30, dark at 33): that is the RL13 (c) ruling, and the tip shows plainly in the squint view.
- V8 yes: gear cap 118 px; screen figures cap 22 px; tach numerals cap 26 px and speed numerals 18 px (sizes from `draw.rs` and `geom.rs`); strokes 1.4 px and up.
- V9 yes: the limiter flash map marks no digits (`flash_map_30-41.png`); the figures refresh at 4 Hz.

**C. Hierarchy and colour**
- V10 yes: the gear and the limiter red outlast the figures, numerals and plate in every squint view.
- V11 yes: static p95 0.090, at or under 0.2; static parts dimmer than the live data. The areas over the cap are named: the screen row labels and units (areas 1 to 17, 0.62 to 0.74, at most 852 px each, kept bright for the blur gate) and 2 px of a speedometer tick at 0.214. The OLED care's idle dim and orbit apply.
- V12 yes with a departure: red only for the red zone from the shift, the limiter and low fuel; in every `cvd` panel the limiter reads by position and the tip's brightness. The base-hue budget (80% of lit pixels) is not met, logged in RESEARCH (the Utopia's cream print and cyan and yellow screen).

**D. The real display and the board**
- V13 **no** (one run): "I don't know." Not fixable on this branch without the plate's finishes (Lead · Design).
- V14 yes: the frozen inventory F1 to F9 against ref_01 and the render. F1 matched; F2 matched (porthole at 6 o'clock, toothed wheel turning); F3 matched (red from the live shift, RL18); F4 a logged departure (270°); F5 matched (needles within 1° of the data, unit tests); F6 matched (board v3.3); F7 silhouette matched, finishes logged; F8 matched; F9 logged.
- V15 yes for the masses and their arrangement, the same answer in both orders (gate sheets `r1_gate_182a5b4d/r3_r9_parity/ahp_ref_coarse.png`). The light differs: the car's silver faces and crescent are bright, the build's are dark (logged, OLED cap).
- V16 yes: `v34_vs_render_02.png`; every zone in the same place and size; the render is richer than the board, whose dials are the same plate.

**E. Materials, light and glass**
- V17 **no** for the crescent, which reads as plain grey at the full frame (cold reviewer item 1). The dials, knurled bezels, hubs, wheels and bridges read as metal with one key light. Reported: it is the plate finish with Lead · Design.
- V18 yes for the parts the dash has (machined metal, knurl, jewel, turned cones): checked at 1:1 on `cold_cockpit.png` and in Asset check's Checks 4 and 5. Glass checks dropped: no glass.
- V19 NOT ASSESSED: the dash has no glass.
- V20 yes: 0 px not off outside the envelope plus 40 px; the corners are off; no banding in the drum's cylinder gradient (`02_mid_cruise_stretch8.png`).

**F. Motion**
- V21 yes: the needles never overshoot (unit test `the_needle_never_reads_past_the_data_on_a_climb_a_hold_or_an_upshift_drop`); discrete signals change on the data's frame; `motion`: 0 stalls, 0 spikes, idle frames 6 to 9 still.
- V22 yes: tallest 21 px, worst field 656 px² of 21,526 (held 45 to 72); the tip strobes 3 on / 3 off (313 px). The other flashing pixels (107 px at 1 on / 1 off, 63 px uneven) sit along the tach needle in area 1 (4K 1501,1877 112x73): the needle follows the held sequence's rpm bouncing on the limiter frame by frame, which is data, not a strobe; they are under 1% of the field. The slow-flash and one-second count are NOT ASSESSED (section 8).
- V23 yes: `drum_v34.png` and `drum_41-47.png`: the new gear is whole on frame 42 and settled by 43 or 44; no blank or doubled frame.
- V24 yes: `motion` flags nothing; the crown wheels blur round their axis without a flat disc (unit test `an_uneven_needle_step_never_flicks_the_teeth_for_one_frame`).

**G. Regressions**
- V25 yes: `before_after_goldens.png` (goldens at `182a5b4d` against the new ones). The before's main failure, dead TYRES 0 °F and TRIP 0.0 mi rows and a flat white hub plateau, is gone. What the before did better: the plaque said "×1000 rpm"; it now says "×1000" to fit inside the plaque (board v3.3).
- V26 yes: the four goldens were opened (`goldens_v34.png`); every difference from `182a5b4d` is intended (sprites v5.2, cream print, plaque units, G fallbacks, whole drum neighbours, bold type).

## Departures (RESEARCH.md, "Board v3 and v3.1 and the build's departures")

- 270° sweep from −135° (research: about 285° from −150°), so the 6 o'clock porthole is clear.
- The rev scale's end follows the car (one step above the live limiter), not a fixed 0–7.
- No shift lights: the chapter ring, the drum lip and the hub lamp carry the stages.
- The screen shows TORQUE where board v3 had OIL (no oil temperature in the packet) and no drive-mode label.
- The gear drum is 150 px wide with a cap of about 118 (brief: window 220, cap 150); the gear's contrast and blur gate are checked at R1.
- `fuel`, `tyre_temp` and `distance_traveled` are decoded, unverified offsets (root rule 1).

## My calls

- The rev scale's step is 1k, 2k, 5k or 10k, chosen so that at most 11 numerals show.
- The figures refresh every 0.25 s, so digits never churn; the first frame takes the packet.
- The hub lamp is warm from the shift on, the limiter included, and never strobes (R0).

## Known issues / debt

- RL17 is NOT ASSESSED: `Signals` has no "no shift cue" flag (lesson row in `D:\FH6\orchestrators\SKILL-AGENTS-UPDATES.md`).
- `tyre_temp`, `fuel` and `distance_traveled` are unverified offsets (root rule 1). The review telemetry sends no tyre or trip data, so the renders show LAT G and LONG G in those rows (fixed 2026-12-16; before, TYRES read 0 °F and TRIP 0.0 mi).
- The preview harness fixes power at 310 kW × throttle × rpm / limiter, so no render can show a four-digit torque; board v3.3 07 and the unit tests stand in (a shared-tool gap).
- Open with Lead · Design: the plate's recreation gaps (clous faces, plain crescent, lit rim), behind V13, V17 and closing line 27. No ComfyUI asset (line 32).
- Fixed 2026-12-16: the sweep used to start on the first racing frame, and its 650 ms outlasted the review warm-up (30 frames), so every still and the v4.2 goldens showed the needles part-way back from full scale (01_idle at 3,100 rpm and 75 mph) and both crown wheels as the soft "too fast" disc. Now it waits for the rising edge (`a_dash_built_mid_race_never_sweeps`).
- Fixed 2026-12-16: the drum's neighbours were cut by the window and read as stray marks ("<", "K"); they now sit whole at a 102 px pitch and fade with the cylinder (code first, then recorded in board v3.4).
- Flash audit, RL13 option (c) (Lead · Design 2026-12-15 16:23; board v3.2 on Penpot page 07, files in `D:\FH6\dashes\pagani_horologerie\boards\v3.2\`): on the limiter the ring sector and the drum lip hold steady red; only the tip at the sector's limiter end strobes (11° of dial, a 31 px chord, white-hot `#FFE8EC` lit, red-dark `#3A1612` off, behind a black seam). Board on/off diff: changed box 23 × 33 px, 0 red px. Dash sequence (`visual-review flash mockups/PaganiHorologerie/sequence --frames 30-41`): tallest flashing part 21 px (≤ 42: yes), worst 10° field 407 of 21,526 px² (yes), red flash 1 px at 30 Hz where the needle crosses the red zone as it bounces on the cut (not the tip). Before (c), the lip and ring strobed red over 174 × 185 px (a no).

## Checklist at the R1 fixes (2026-12-16, plate v6.1; answered again on plate v7)

Answered at the R1 fixes (2026-12-16) on this head, line by line against `CLUSTER_PROMPT.md` "Closing review (fixed checklist)". The six-lead panel (line 40) is run by orch-hypercar after R1, and its findings go under `## Review panel`. Evidence paths are under `mockups/PaganiHorologerie/` unless named otherwise.

**A. Hard rules**
1. yes: the module reads no buttons; a search for `buttons`, `0x1000`, `0x2000`, `0x4000`, `0x8000` and `0xF000` in the module finds nothing.
2. yes: no `todo!()` or stub. TORQUE is derived from the covered `power` and `current_engine_rpm`. The fields the golden packets do not cover are named in `readout.rs` and `docs/TELEMETRY_USAGE_MATRIX.md`: `fuel` (hidden when full at 0.995 or not sent), `tyre_temp` and the trip distance (`race_progress`). When the game sends no tyre or trip data, those rows show LAT G and LONG G from the covered acceleration (board v3.3).
3. yes: no `unwrap`, `expect`, `panic!` or `unsafe` outside `#[cfg(test)]` (the `expect` hits are in the test modules of `scale.rs` and `stages.rs`).
4. yes: `format!`, `Box::new`, `tracing::` and `std::fs` appear only in `hardware.rs`'s load (run from `new()`), `make()`, and tests; `warm_frames_do_not_allocate` passes in `dash_gates`.
5. yes: every state 0.158 to 0.269 ms GPU, sequence p99 0.296 ms (Verification output). The catalog lists the cockpit view only.
6. yes: own share −0.061 ms p50 (dash 0.702 / 1.276 ms p50 / p99, scaffold CarplayIsland 0.763 / 1.274 ms). The app's p99 over 1 ms shows in the scaffold run too, so it is reported to orch-hypercar as host time, and no shared code was edited.
7. yes, with two logged departures (RESEARCH.md): the needles use the tokens' needle spring with damping held at 1 or more, and their shown value never passes the data (`the_needle_never_reads_past_the_data_on_a_climb_a_hold_or_an_upshift_drop`); the gear drum rolls on its own critically damped spring, and the new gear is readable from the first frame (`drum_41-47.png`). Discrete signals and the figures change on the data's frame.
8. yes: the module draws only from `draw()`, which the host does not call while it hides the dash; the start-up sweep runs only on an observed race-on edge.
9. yes: no non-Rust source added; board generators live on `D:` outside the repo.
10. yes: every commit on the branch is `TJX <TJX@Ngage.com>` with no co-author trailer (`git log origin/main..HEAD`: 0 trailers). A search of the module, its assets and the matrix row finds no real name or personal path.
11. yes: nothing was copied to the game folder or the mirror.
12. yes: no new dependency.
13. yes: real output under Verification output (fmt, check, clippy, dash_gates 10 passed, the module's 44 tests twice, the workspace test). The workspace `check` and `clippy` cover `-p fh6-clusters -p asset-forge`.

**B. Rendering laws**
14. yes: the kit's painter is premultiplied linear; transparent is `Color::BLACK.fade(0.0)`.
15. yes: `g5_hostile_telemetry_and_odd_targets_stay_finite` passes; the scale guards a zero limiter (`Scale::rev(0.0)`), and the row fit is clamped to 0.5–1.
16. yes: every sprite lookup has a procedural branch (the hub falls back to a circle, the plate to drawn rings); `dashes_build_and_draw_without_assets` passes; sprites load once in `new()`.
17. yes: MSDF text from the kit; the figures use tabular widths in fixed right-aligned columns; when the user picks a font, `input.fonts.display` replaces the gear, numeral and value faces (`mod.rs`, `update`).
18. yes: `stretch` on 02: 0 px not off outside the envelope plus 40 px; corners off; no full-canvas fill.
19. yes: the cluster has no wall clock (time comes from the frame input); `cargo test -p fh6-clusters --lib pagani_horologerie` passed twice in a row, and the goldens checked twice without a rewrite.
20. yes: the palette roles carry the build-up (`ink`) and the alarm red (`warning`). The hex constants in `draw.rs` and `stages.rs` are the Utopia's own print, screen and lamp colours, which have no token (board v3.4, RESEARCH.md).
21. NOT ASSESSED: the dash has no glass, reflection or spectral effect.

**C. Design**
22. yes: the gear reads first (cold reviewer Q1; glance 14.9 to 16.5:1), then the needles and the limiter ring, then the screen figures, then the dial print, the bezels and labels (squint views, V10).
23. yes: in the four cockpit composites the gear passes the blur gate at 7:1 or more, the speed numerals at 5.3 to 5.6:1, and the lit ring at 5.1 to 5.7:1.
24. yes: drawn round (1920, 1835); `stretch` 0 px outside the envelope; the cockpit view is the only one the catalog lists.
25. yes: RESEARCH.md names the Pagani Utopia's cluster with its sources, the F1 to F9 inventory and the departures table.
26. yes: the dials, screen, drum and logo plaque are their own `geom.rs` zones; the crescent housing is the Utopia's own (ref_01).
27. **no, reported**: the dials, bezels, hubs, crown wheels and bridges read as machined metal in the full frame, but the crescent reads as plain grey (cold reviewer item 1, V17). It is one of the plate's recreation gaps (clous faces, plain crescent, lit rim) with Lead · Design; the plate is not changed on this branch until it rules. There is no ComfyUI asset (line 32).
28. yes: the limiter tip strobe (frames 30 to 41, held 45 to 72) and the gear change (42 to 44) each show in the sequences; the Utopia has no shift lights, and the ring stays dark until the build-up at 0.85 × the shift; in free roam the TYRES and TRIP rows become LAT G and LONG G, so no `---` or dead box shows; static ring print p95 at or under 0.2.
29. yes: palette roles and fonts from the frame input; the logo zone shows the car's emblem or the custom name (`TJX` in the goldens), and a square emblem fits the oval (`review/emblem_square_vs_wide.png`). The AMG and Retro clauses do not apply.

**D. Workflow and assets**
30. **no, reported (cannot be fixed afterwards)**: research, then Penpot, then Blender. No ComfyUI step ran for this dash (line 32).
31. yes: page `07 · PaganiHorologerie` `aafb1b1d-d2ca-802d-8009-07f01e2754ec`; boards v3.3 and v3.4 have eight states each, IDs in `README.md`.
32. **no, reported**: the Blender assets (plate v5.1, sprites v5.2) are used and ledgered in `assets/clusters/pagani_horologerie/ASSETS.md`, but no bespoke ComfyUI asset is. A ComfyUI texture would change the plate, which waits for Lead · Design's ruling on the recreation gaps; orch-hypercar owns the recipe.
33. yes: runtime assets are compressed in git; the masters are in `D:\FH6\dashes\pagani_horologerie\masters\` (`hero_pagani_*`, `v4.2_2026-12-15` and earlier, `google-drive\`); `HISTORY.md` and `TASK.md` have the 2026-12-16 entry.
34. **no, reported**: every GPU job queued through `gpu-lock` on the local lane, no cloud lane. One hold on 2026-12-16 broke the rule: a `take` for the live bench sat for about 4 minutes with no job running (the script piped `take` into `tail`, which waited for it), until I stopped it. The bench then ran as one `gpu-lock run`.
35. **no, reported (cannot be fixed afterwards)**: the direction check ran late, at the R1 fixes, not with the first build's render (2026-12-15). Its self-review, decision (go with changes) and findings are under `## Direction check`.
36. yes: `mockups/PaganiHorologerie/index.html`, written by `preview-export`.
37. yes: 60 s with `mock-udp` streaming, no error; 5730 frames; receive-to-present and CPU rows are in Verification output; `motion`: 0 stalls, 0 spikes.
38. yes: findings and yes/no only; no scores.
39. no, reported (V17 pending): V1 to V26 are answered under `## Visual review`; V5, V13 and V17 are noes, and V17 waits for plate v6 and its Lead · Design stage-4 look (gate round 2).
40. Pending: orch-hypercar runs the six-lead panel after R1.

**E. Visual quality bar and reuse**
41. yes: RESEARCH.md's reuse gate (KPR) names each kit and `common/` part with its reason for use or not; every master was checked at 1:1 by Tools · Asset check.
42. yes, with the reported noes: reference against render in both orders (`D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\r3_r9_parity\`), before and after (`review/before_after_goldens.png`), the envelope bounds (`stretch`), a four-digit torque that fits (board v3.3 07, `const` assert on `ROW_ROOM` and `a_row_too_wide_for_its_column_shrinks_and_one_that_fits_does_not`), and the square emblem (`review/emblem_square_vs_wide.png`). The materials item is the crescent and the dark faces (line 27).
43. yes: linear luminance (`static` p95 0.090; the over-cap areas named under V11), true-black floor (`stretch`), no glass (NOT ASSESSED), the fuel row hidden at 0.995 or more (`fuel_hides_when_full_or_not_sent_and_warns_when_low`), parked GPU: NOT ASSESSED as a dimmed p50/p99. No tool times the dash under the idle dim: `preview-export` times one frame per state with no dim, and `bench-render` has no parked or dimmed scenario (a shared-tool request). The proxy is 01_idle's single-frame GPU time, 0.158 ms (gate round 2, OOP9); the parked CPU is 0.739 ms p50 (live bench, `parked`). The hood daylight check is NOT ASSESSED: cockpit only.
44. yes, except the cadence: blur gate yes; transitions land on the data's frame (RL9); flash yes (tallest 21 px, worst field 656 of 21,526 px²); `cvd` yes (RL19); limiters 4,500 to 24,000 rpm in `scale.rs`; gear 10 rolls on the drum (`drum.rs` tests); goldens only on WSL lavapipe, no `*.actual.png` staged; the cockpit-to-hood switch is NOT ASSESSED (cockpit only). **No, reported**: the 20 to 30 minute progress cadence was not kept through the long GPU runs.
45. yes: plate v5.1 (`b17d3a80`, Asset check PASS Check 4) and sprites v5.2 (`cdf3c1f0`, PASS Check 5).

**F. Rev-limiter law**
- Golden rule: yes. The Utopia has no shift lights, so none are added; the tach's chapter ring, the drum lip, the hub lamp and the limiter tip carry the stages (RESEARCH.md, with TJX's words).
- RL1 yes: build-up and shift on the ring, limiter on the ring sector and the lip, the strobe at the sector's tip (board v3.4 05, `03_redline_strobe.png`).
- RL2 yes: unit tests in `stages.rs` change the ring, lip and lamp on the same frame.
- RL3 yes: the tip is an emissive core behind a black seam (`D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\r1_r6_r7_r10_r11_r12\limiter_tip_on50_off46_4x.png`).
- RL4 yes: rest (01), build-up (sequence 25), shift (`h1_shift_held`), limiter (`h2_limiter_held`) are four different pictures (`review/v7_squint_tach.png`).
- RL5 yes: the held shift shows no flashing area; only the limiter tip flashes.
- RL6 and RL7 yes: unit tests in `stages.rs`.
- RL8 yes: the stages read `Signals` (raw rpm, shift rpm, on limiter); no spring decides a stage.
- RL9 yes: the first frame past each threshold shows the state, and the tip is lit on its first limiter frame.
- RL10 yes: frames 42 to 44 release the limiter look on the upshift.
- RL11 yes: at glance size the shift frame's ring is 0.302 bright against the last build-up frame's 0.267, at 5.7:1 (`glance --zone ring`, `review/rl11/`).
- RL12 **no, reported**: the ring reads by area and shape at 960x540, but the blind reader could not tell the limiter frames from high revs ("high or limiter, don't know which", frames 03 and 04): a still shows the tip in one phase only. One run; not rerun.
- RL13 yes: option (c) as ruled; tallest 21 px, 10 Hz (3 on / 3 off), worst field 656 of 21,526 px², no red flash from the tip.
- RL14 yes in the unit test (2 Hz breath at 40%); the render is NOT ASSESSED because `preview-export` hardcodes `reduced_flash: false`.
- RL15 and RL16 yes: `red_zone_and_numerals_hold_at_every_spec_limiter` covers 4,500 to 24,000 rpm.
- RL17 NOT ASSESSED: `Signals` has no top-gear flag (Lead · Design).
- RL18 yes: the dial print stays cream until the shift (board v3.3); at idle and in cruise the only red is the printed limiter mark at relative luminance 0.094 (`review/rl18_01_idle_red_zone_4x.png`, `probe`).
- RL19 yes: the stages differ by luminance, position and the tip's timing (`D:\FH6\dashes\pagani_horologerie\review\r1_gate_182a5b4d\r1_r6_r7_r10_r11_r12\rl19_lum_build_shift_limiter_deut.png`).
- RL20 yes with the logged departure: the lip wraps the gear, warm at the shift and steady red on the limiter; no HeroGear pulse and no strobe beside the gear, by Lead · Design's RL13 (c) ruling (RESEARCH.md row RL20).
- RL21 yes: the RESEARCH.md stages row describes option (c) and quotes TJX's golden rule.
- RL22 yes: `h1_shift_held`, `h2_limiter_held`, and the limiter unit tests in place of other cars.

## What the next phases must know

To fill at the close.
