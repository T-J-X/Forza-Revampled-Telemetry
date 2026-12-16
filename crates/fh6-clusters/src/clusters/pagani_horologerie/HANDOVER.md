# HANDOVER: PaganiHorologerie (build #34, Hypercar, Classic Analog, recreation of the Pagani Utopia cluster)

Thread `Build PaganiHorologerie dash`, branch `claude/laughing-goldwasser-e3ac26`, PR #134. This is the skeleton, opened on 2026-12-15 while the drawing code waits for plate v4 (pipeline stage 4). Its checklist section is titled "Closing checklist" until the close; at the close it becomes `## Closing review` and is followed by `## Review panel` (root `AGENTS.md` rule 12, `review_panel_gate`).

## State

| Item | State on 2026-12-16 |
|---|---|
| Board | v3 (R0 PASS, Lead · Design, `D:\FH6\dashes\pagani_horologerie\boards\v3_review_orch-reviewers\FINDINGS.md`), v3.1 (OIL becomes TORQUE, the mode label is removed) |
| Plate | v3 BACK; v4.2 (`7a9593c0`) PASS at Tools · Asset check (Check 2) and Lead · Design's stage-4 look (`plates_v42_stage4_review_orch-reviewers\FINDINGS.md`); v4.3 BACK (Check 3: the disc's grooves crossed the porthole with a hard chord); **v5.1** (`b17d3a80`) PASS at Tools · Asset check (Check 4, 2026-12-16: the porthole bored through the face and cone, a flat dark floor at face level, a polished ring with a key-side shadow; plate static 0.061, max 0.197), in at `d63b679b`. The floor is a flat dark fill: its bead grain is under one 8-bit code, so no bead-blast texture is claimed |
| Code | first build on plate v4.2 (`67fa1333`, `4a0bd4fb`); RL13 option (c) (`fdf982dd`); plate v5.1 and the sweep fix (`d63b679b`) |
| Goldens | 4, on WSL lavapipe on plate v5.1 (2026-12-16): written, then checked twice (SHA-256 of all four unchanged); they replace the v4.2 set of `a89e094e` and `ae62889a` |

## Exit criteria

The Done rule of `CATALOG.md` on `origin/main`; `CLUSTER_PROMPT.md` "Exit criteria". Not yet met.

## What was built

- `geom.rs`: the zone table from board v3 (`gen4.mjs`), in board px with the plate origin `(-720, -320)` from the anchor; tests check it against `*.layers.json` and the envelope.
- `scale.rs`: the 270° rev scale from −135°, ending one step above the live limiter (RL15, RL16); the speed scale (0–360 km/h step 40, 0–240 mph step 30); the live red zone.
- `stages.rs`: the four rev stages on Signals (rest, build-up from 0.85 × shift, steady shift, strobing limiter), the ring's level, the drum lip, the hub lamp and the board v3.1 look per stage (`Look`, `Hue`).
- `drum.rs`: the gear drum (R, N, 1–10), rolling one place on a change.
- `porthole.rs`: the porthole wheels geared 28:30 (tach) and 48:30 (speed), still when the needle is still, fading before they alias.
- `readout.rs`: the six screen figures (BOOST, TORQUE, POWER; FUEL, TYRES, TRIP) in both unit systems, refreshed four times a second.
- `needles.rs`: the needle springs with feed-forward and the first-race-start sweep (350 ms up, 300 ms down), run only on an observed `race_on` false → true after launch: a dash built while racing (a rebuild, the OSD, a review still) takes the car as it is, as RetroCyber's boot and PorscheAnalog's panel finding 1.
- `hardware.rs`: the plate and the needle, crown-wheel and bridge sprites, three keys each, loaded once and cross-faded by the virtual light; a test checks every ledger file's PNG size.
- `draw.rs`: the plate (or the procedural plate), the screen (drum, lip and six figures), the tach (red zone from the live shift, the chapter-ring fill, ticks and numerals per car, the porthole, the needle and the hub lamp), the speedometer, and the logo zone (the car's brand or the custom name). A crown wheel that spins too fast for its teeth fades to a soft disc ([`porthole::teeth`]).
- `docs/TELEMETRY_USAGE_MATRIX.md`: the row reads `rpm`, `max_rpm`, `gear`, `speed`, `g_lat`, `power`, `boost`, `tyre_temp`, `fuel`, `race_progress` (dash_gates G2/G3).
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

Goldens on plate v5.1 (2026-12-16): the same three steps (Write, Check, Check, each `1 passed`, then `sha256sum -c` OK for all four PNGs). Goldens on plate v4.2: `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))`, then `Check` twice (1 passed each, no `.actual.png`), then a second write whose SHA-256 matched the first for all four PNGs. `cargo test -p fh6-clusters` (Windows): every suite passed, dash_gates 10/10.

Workspace gate on plate v5.1 (2026-12-16, head after `d63b679b` with the new goldens): `cargo check --workspace --all-targets` rc 0; `cargo test --workspace` rc 0, no failure (fh6-clusters lib 461 passed); `cargo clippy --workspace --all-targets -- -D warnings` rc 0; `cargo fmt --all -- --check` rc 0; `cargo test -p fh6-clusters --test dash_gates` 10 passed.

Still to fill at the close: `cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `cargo test -p fh6-clusters --test dash_gates`, the goldens twice on WSL lavapipe, the `preview-export` GPU lines and the live bench (active, parked and a scaffold dash).

## Visuals

To fill: the before and after pair, the four states, the sequence, and `docs/handover-shots/cluster-pagani_horologerie-*.png`.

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
- The review telemetry carries no tyre temperature, so TYRES reads 0 °F in the renders; `tyre_temp`, `fuel` and `distance_traveled` are unverified offsets (root rule 1).
- Fixed 2026-12-16: the sweep used to start on the first racing frame, and its 650 ms outlasted the review warm-up (30 frames), so every still and the v4.2 goldens showed the needles part-way back from full scale (01_idle at 3,100 rpm and 75 mph) and both crown wheels as the soft "too fast" disc. Now it waits for the rising edge (`a_dash_built_mid_race_never_sweeps`).
- The drum's neighbours (the gears above and below) are cut by the window as on a date disc; checked at R1 for legibility.
- Flash audit, RL13 option (c) (Lead · Design 2026-12-15 16:23; board v3.2 on Penpot page 07, files in `D:\FH6\dashes\pagani_horologerie\boards\v3.2\`): on the limiter the ring sector and the drum lip hold steady red; only the tip at the sector's limiter end strobes (11° of dial, a 31 px chord, white-hot `#FFE8EC` lit, red-dark `#3A1612` off, behind a black seam). Board on/off diff: changed box 23 × 33 px, 0 red px. Dash sequence (`visual-review flash mockups/PaganiHorologerie/sequence --frames 30-41`): tallest flashing part 21 px (≤ 42: yes), worst 10° field 407 of 21,526 px² (yes), red flash 1 px at 30 Hz where the needle crosses the red zone as it bounces on the cut (not the tip). Before (c), the lip and ring strobed red over 174 × 185 px (a no).

## Closing checklist (to answer at the close)

Every line of `CLUSTER_PROMPT.md` "Closing review (fixed checklist)" gets yes or no with its evidence. Answers known now are marked; the rest are open.

**A. Hard rules**
1. No A, B, X or Y: open (the module reads no input; check at the close).
2. No placeholder: open. OIL was dropped for TORQUE, derived from `power` and `current_engine_rpm`; fuel, tyre and trip are unverified offsets.
3. No `unwrap`, `expect`, `panic!` or `unsafe` in non-test code: yes so far (models only).
4. No allocation in `update` and `draw`: open (the figures use `StackStr<16>`; no `format!` in the models).
5. GPU under 0.5 ms: open.
6. CPU share under 0.3 ms: open.
7. No smoothing beyond the kit springs: open (needles use `springs.needle`, the drum `springs.fast`).
8. No drawing while hidden: open.
9. No non-Rust source: yes so far.
10. Commits by TJX with no trailer; no personal data: yes so far.
11. Nothing copied to the game folder: yes.
12. No new dependency: yes so far.
13. The cargo commands: open.

**B. Rendering laws** 14–21: open (no draw code yet).

**C. Design** 22–29: open.

**D. Workflow and assets** 30–40: open. Line 31: board v3 and v3.1 exist on D:; their Penpot IDs are not yet in `README.md`. Line 40: the six-lead panel is run by orch-hypercar.

**E. Visual quality bar and reuse** 41–45: open. Line 45: plate v3 BACK; plate v4 must PASS first.

**F. Rev-limiter law**
- Golden rule: the Utopia has no shift lights, so none are added; the chapter ring, drum lip and hub lamp carry the stages (board v3, R0 PASS).
- RL2, RL4, RL5, RL6, RL7, RL9 (stage frames), RL10, RL11, RL13 (timing), RL14, RL15, RL16, RL20 (lip at the shift): unit tests in `stages.rs` and `scale.rs`; the renders and audits are open.
- RL17: NOT ASSESSED (no Signals flag).
- RL1, RL3, RL12, RL18, RL19, RL21, RL22: open (renders).

## What the next phases must know

To fill at the close.
