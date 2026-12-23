# BugattiTourbillon: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is the first commit on `main` that touches this dash's module. It was one of the Phase 3 catalog's 48 dashes (catalog row 9). The brief records that v1 drew a grey plate with a gear smaller than its speed and a cog icon.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") placed it in the Hypercar category as build #25, family Classic Analog, cockpit, with the empty recipe. The four scaffold goldens on `main` show the under-construction frame (their commit date is not in the sources).

### 2026-11-28 · Pre-build library
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b re-render: swatch exposure, lit LEDs) produced the kit in `assets/clusters/bugatti_tourbillon/prebuild/`: the swatch `brushed_steel_linear` and the sprite `jewel_lens_30`. Côtes de Genève stripes and the cage glTF were left to the thread. RESEARCH.md §8 names the source as PR #18 (`claude/project-thread-ib67x9`); the merges `796a0c62` and `77339b13` into that branch appear in the module's log.

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": the real cluster has three dials, concentric speed and rpm hands, a small digital window, eight hands on eight Faulhaber steppers and visible gear trains and racks; no source puts a tourbillon cage in it; the brief's one dial and cage are not the real car; tolerances are 5 to 50 µm; six LIBRARY GAP lines. No photo was viewed in that pass.

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line: for a recreation the real car wins, and the brief needs updating.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\bugatti_tourbillon\` holds `research\` (README.md, RESEARCH.md, spec.md), `masters\prebuild-worktree\computed\` (chrome and gold Fresnel LUTs), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash; it records TJX's "amater hour" on the family's pattern-setter `PorscheAnalog`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\bugatti_tourbillon\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\bugatti_tourbillon\research\references\`, and everything else to `D:\FH6\dashes\bugatti_tourbillon\masters\google-drive\`. On Drive the folder held: `hero_prebuild_bugatti_tourbillon_brushed_steel_linear`, `hero_prebuild_bugatti_tourbillon_jewel_lens_30`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-15 · Dash thread started, board v2.6 passed R0
The dash thread (branch `claude/admiring-cray-fd889f`, draft PR #135) started from orch-hypercar's brief #25 and merged `origin/claude/orch-hypercar-aefcbe`, which carried the research, boards v1.1 to v2.4 and the first Blender plate (`e46cb722`, `84e64a27`, `abfba8b5`). Board v2.5 put the seven shift rubies in gold chatons on the chapter ring from the live shift rpm to the limiter (RL15). v2.5b drew them as one row, and v2.6 made the limiter's on phase white-hot with the red inlay lit full (RL4). Lead · Design passed v2.6 at R0 on 2026-12-15, with the flash audit of the live limiter sequence carried into the code. Code: `4b3e7948` (the rubies' state machine). Assets: `c0c487a2` (chatons smoked, lit and white-hot) and `83f84e08` (plate and smoked chaton capped under 0.195 for the static-highlight rule; Asset check PASS, round 2; Lead · Design stage 4 "PASS for draw code").

### 2026-12-16 · Plate v2, the draw code, and plate v3
`4238df16` plate v2 (Lead · Design's stage-4 notes): body p95 0.065 to 0.087, sparse streaks, hub catchlight, and a ComfyUI SDXL frost on the sub-dials (seed 25025). Lead · Design and Asset check both sent it BACK: the glints were clamped, not kneed; the frost read as mottled stone and dropped the board's clous; and the sub-dial rims had speckles. Plate v3 renders 3 stops down so the 16-bit master keeps the glints and rolls them off on a soft knee; it brings back the clous, baked constant across keys with the ComfyUI frost evened over 16 px under it, and satins the sub-dial rings. The draw code (`mod.rs`, `draw.rs`, `art.rs`, `train.rs`) replaced the scaffold: concentric speed and rev hands, the retrograde gear train (centre ratio 0.178, alias blur), the window, the two satellites, the rubies, the inlay and the rim. GPU p99 is 0.266 ms. One finding from my own direction check: on a 97 % shift band the rubies collapsed into a 12 px stripe, so the row now keeps the board car's finest pitch (8.9 px) and starts below the shift when the band is narrower, while the inlay still runs from the shift to the limiter. The rubies stage off the tokens' `revStages` (stages 1 to 3, 120 rpm hysteresis).

### 2026-12-16 · Board v2.7: 1:1 with the real car, in mph
TJX on the first code render: "yoo nice dont drift from the real one needs 1:1 we do mph". Board v2.7 (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.7\`, gen27 from gen26) and the code changed to match the real cluster, measured on the straight-on reference 02 and scaled by the speed numerals' radius:
- the MPH dial runs 0 to 360, with numerals every 30 and ticks every 10, as on Bugatti's VP1 MPH plate (reference 12); the 350-by-50 scale converted from km/h is gone;
- the unit is printed small between 0 and the first numeral;
- the window is the real one: the speed centred with its leading zeros dimmed, the gear a small letter at the left (cap 15), the unit under the speed;
- every hand is white polished steel with a lume insert.
This reverses two of Lead · Design's v2.1 fixes: the gear leading the window at cap 58 or more, and the rev hand's accent tip. A ruling on each was asked in `reviewers\requests\20261216-0848_BugattiTourbillon_board_v2.7_R0.md`.

## 2026-12-16 11:40 UTC: plate v3 and the lacquer hands committed with what the render uses

- Plate v3 (Lead · Design stage 4 and Asset check BACK on v2): each sub-dial face is set to one mean linear luminance, `FACE_MEAN` 0.03 (the lower face had rendered at 0.017); measured after the re-bake 0.0294 to 0.0297 on all three faces; body p95 0.075 to 0.090, max 0.328, glint p95 0.188 to 0.192.
- Every hand is white lacquer (`mat::enamel`) instead of polished steel, which mirrored the dark studio in the swing keys and left only the lume lit; the real batons are white (RESEARCH.md §11.2 item 2).
- RESEARCH.md §11.v (boards v2.5 to v2.7 and the build, with TJX's words) and the Classic Analog family line on the rubies (RL21) land in this commit with the recipe, the assets and HANDOVER.md's frozen expectations.
- Board v2.7 is on Penpot page `07 · BugattiTourbillon` (README.md lists the board IDs).
- orch-hypercar's gate pre-walk at b40389d2 (8 NO, 4 PENDING; `D:\FH6\dashes\bugatti_tourbillon\review\gate_prewalk_b40389d2\GATE-PREWALK.md`) is worked next: board v2.8, then code.

## 2026-12-16 11:45 UTC: boards v2.8 and v2.8a, and the code for the gate pre-walk
- Board v2.8 (orch-hypercar's pre-walk at b40389d2). Changes:
  - plain frosted sub-dial faces;
  - a brushed-steel X bridge and a square hub plate with a turned centre;
  - the fourth ruby at 9 o'clock with the 44 px logo zone beside it (28 x 44 since board v2.8b r3);
  - speed hand 0.84 R;
  - every static print at or under 0.19;
  - speed ticks clear of the rubies;
  - the inlay steady on the limiter and the gear pulse;
  - the satellite type fixes;
  - the right dial's wheels and numerals 2 to 10;
  - the fuel hand dimmed at a full tank.
  Lead · Design's R0: everything yes except RL13 (the flashing box was 27x61 px).
- Board v2.8a: only the last stones flash (four at the board car; diff box 21x35 px). In Name mode the driver's name goes on the 1 / 250 plate. Re-check asked at 11:39.
- Code that follows the boards (uncommitted until the re-check):
  - `printed()` caps every static colour;
  - `jewels::inlay_level` and `RowGeometry::strobe_from`;
  - `HeroGear::update_on_limiter`;
  - the logo zone always draws through the shared `logo_zone` (brand) at the static cap, and Name mode uses the plate;
  - `has_band` (`MIN_LIMITER_RPM`);
  - `REV_TOP_MAX` 40 with saturating maths and numerals every 5 thousand past 24;
  - named constants, `pub(crate)`, `#[expect]`, and `arc_text` measures each glyph once;
  - new tests: RL14 breath, the 120 rpm hysteresis to the rpm, the steady inlay, the strobe window, the band floor, and the numeral steps.
- Recipe (Blender after the re-check):
  - plain sub-dial faces;
  - `bridge_steel` and `hub_turned`;
  - the hub plate and the 9 o'clock jewel, with no logo recess;
  - sprites `wheel40`, `wheel18` and `hub_cap`;
  - `hand_speed` at 0.84 R;
  - `bake_sub_faces` returns an error on a size mismatch instead of doing nothing.
- RESEARCH.md §11.5 now matches the code, and §11.v has the v2.8 rows and the corrected inlay row. spec.md has the current design.

## 2026-12-16 12:20 · board v2.8b (wordmark brands on the plate), plate v3.2

- The 12:01 code render showed the default car's logo (Porsche, car 3667) as a 44 x 5 px bar in the zone, because the shared library's Porsche "dial" art is an 8:1 wordmark. 60 of the 91 brands' dial art is wider than 2.5:1.
- Board v2.8b: art wider than 2.5:1, or a brand with no art, is engraved on the 1 / 250 plate at 90 px wide, and the 9 o'clock ruby stands alone. In Both mode the wordmark and the driver's name share the plate on two lines. Square emblems stay in the zone.
  - Lead · Design 12:14: yes, with one fix: the board's Toyota example must be the real emblem, not clipped text.
  - Board r2 shows the shipped Toyota dial art fitted whole (`boards\v2.8b\`).
- Code:
  - `is_wordmark()` reads the loaded art's own size;
  - `draw_plaque()` covers 1 / 250, the name, the wordmark, or both;
  - test `every_brand_logo_lands_whole_and_legible` walks all 91 `assets/logos/*_dial.png`;
  - test `the_wordmark_rule_reads_the_art_or_the_name`.
- Plate v3.2: the 12:01 plate v3.1 measured sub-dial face means of 0.013 to 0.014, against a target of 0.03.
  - Cause: the plain `m::plate` metal faces rendered at about 0.006 before the bake, and the bake's lift was capped at 2.5 (0.0139 / 2.5).
  - Fix: the faces are now plain frosted black paint (`mat::matte`, roughness 0.6), and the lift cap is 4.0.

## 2026-12-16 12:40 · board v2.8b r3 (logo zone clear of the train, static prints at the board level)

- Measured on the 12:20 code render:
  - with car 247 (Toyota), the centre wheel's teeth (out to x -47) covered the zone's right 15 px and clipped "TOYOTA";
  - `visual-review static` put the window's "mph" at 0.575, because board v2.8a drew it at #D0D4DA;
  - the movement sprites drew at full white (p95 0.48 to 0.86), while the board paints the train at #7E848B.
- Board r3 (`boards\v2.8b\`, Penpot page `07 · BugattiTourbillon` at y 18200):
  - the logo zone is 28 x 44 at (-63, -76), clear of the 9 o'clock ruby's setting (x -80) and the teeth;
  - art wider than 1.75:1 goes to the plate, so every emblem keeps at least 16 px on its short side;
  - "mph" is at the labels' level;
  - the train is #767C83 (Y 0.199).
- Lead · Design 12:30:
  - (1) yes, with a nit: the dial art's 4 px "TOYOTA" line cannot be read. That art is the shared logo library's, and no emblem-only Toyota dial art exists, so this is reported as a shared-code request;
  - (2) yes;
  - (3) yes, on condition that the train is at or under 0.20 and its glints at or under 0.35, measured on the code render.
- Code:
  - `LOGO_SIZE` 28 x 44 and `WORDMARK_ASPECT` 1.75;
  - const asserts keep the zone clear of the wheel's teeth and the ruby;
  - the movement sprites are tinted `ink.intensity(0.22)` and the hub cap 0.27;
  - the unit is printed at `Y_LABEL`.
- Measured on the 12:36 render (`01_idle`, centre train annulus with the hands masked):
  - p50 0.069, p95 0.181; no pixel above 0.35 except the live hands;
  - `static`: p95 0.170, yes; static dimmer than live, yes;
  - GPU p50 0.213 ms, p99 0.217 ms.

## 2026-12-16 12:44 to 13:15 · board v2.9 and v2.9a, the realism rework TJX asked for

- TJX looked at the states sheet and asked "do you think realistic ?". The answer was "No, not yet". The cold reviewer's blind read 2518 found a dull charcoal housing, flat openings, flat cogs under a flat X, grey numerals, a ruby column that read as "a separate stack of beads", a pasted-on yellow window frame, and a cluster that read as a dim grey mass.
- TJX then said: "if you pause everything until this is finished ... then you will render and do it". So on this dash the real car's bright aluminium and white numerals win over the 0.20 static cap; OLED care is the app's pixel orbit and idle dim.
- Board v2.9 (`D:\FH6\dashes\bugatti_tourbillon\boards\v2.9\`):
  - the housing and bezels are bright aluminium, and the speed ring is black with white numerals;
  - the rev ring is brushed grey with a polished inner ring;
  - the window is the real D-shaped lens, and the amber rim is gone;
  - the sub-dials are sunk in polished bezels, and the right dial has the blue CHARGE arc;
  - **the rev instrument is the real dial's red zone** (golden rule: the device the reference has), and the ruby row is gone.
- Lead · Design R0 at 12:54 held on three fixes, with direction yes. In the Lead · Design chat TJX added "it looks like it misses alot of materials also", which became fix 4: the board must show the Blender materials, composited at 1:1 beside ref 02.
- Board v2.9a (`boards\v2.9a\`) and code:
  - (1) the strobing tip is 28 px with a 2 px glow and white on its on phase: measured 19 x 32 px, 2 red px;
  - (2) the numerals are a constant 0.74, under the 0.75 print cap. Static lit pixels measure median 0.17, p95 0.73, p99 0.76;
  - (3) the X bridge and hub plate have dark faces (≤ 0.12) over bright bevels, the hands have a 2 px dark outline, and the right dial's X is dark titanium;
  - (4) recipe materials:
    - brushed aluminium housing, polished anglage, four slotted screws, machined dark walls in the openings;
    - black lacquer speed ring, sunray rev ring, glossy black D lens;
    - plate balance body about 0.30, highlights soft-kneed to 0.75;
    - the Asset check nit: the train sprites roll off under white (`cap_highlights` 0.7 / 0.95).
- Code: `jewels.rs` became `zone.rs` (`RedZone`: the same latch, hysteresis and stages):
  - rest is the printed line, and the build-up has three brighter steps;
  - at the shift the zone is full with a glow and the gear turns red (RL20);
  - on the limiter only the last 28 px strobe white-hot.
  - The chaton sprites and `shift_chaton_*` assets are removed.

## 2026-12-16 13:35 · v2.9a rendered; its blind read fails

- Plate v3.3 and the sprites rendered at 13:25, and the kit render at 13:27. Static lit p99 0.742, X faces 0.013, housing top 0.27.
- Blind read 2526 (cold reviewer): gear 8/8 and speed 8/8; frames at 82 % and over called high outright 0/6; the rpm hand never read with confidence. "I could not tell the hands from the four grey X bars of the movement."
- Cause: the X's dark faces leave two thin bright bevel lines per arm, the same form as a hand.
- Defects found on the render: the limiter's off phase leaves a black bar in a red halo; the lower triangles' edges run through the centre dial; the speed ring and the window lens have the same grey.
- TJX at 13:20, in Lead · Design's chat: "it does wowrk biy biulding a board first is usually better when this complex". Code waits for the board.

## 2026-12-16 14:00 to 17:34 · boards v2.9b and v2.9c, plate rounds 1 to 20, and the board in code

- Reference 02 was traced (`boards\v2.9b\MEASURED.md`): the hull, all four openings, the rev ring, the window and the left carrier of v2.9a were wrong, the dial centres and radii right. TJX on the way: "your missing fdepth, materials, cluster accuracy", "its close but as you see bevels ,issing, inside bevels, depth and complexcity, accuracy", "so close", "also cutouts are off", "how theyre milled, on bevels / depth there , location".
- Lettering is placed by measurement (TJX, 14:59: "alot of the text is just been slapped on not careflly placed"), and the window carries the current car's logo.
- The shift cue is the hardware's own: the rev ring takes heat colours behind the hand, the rubies light one by one into the shift, and the last 28 px of the red line strobe on the limiter.
- Blind reads 2916, 2918 and 2919 were not a pass, 2920 was: Lead · Design lets the revs be read from the end of the heat ring where the hands overlap.
- Asset check passed plate round 20 (brackets at 0.90 ink), Lead · Design the board (R0) and the code render.
- Code at `ec65a6fa`: 30 dash tests, `dash_gates` and clippy passed at `b7c9eb07`.

## 2026-12-21 and 2026-12-22 · board v2.9d: what the hardware gate still missed

- The real toothed racks, levers, springs and the slide are in the open ring; the lower openings are retraced to the window's corner; the housing over the pods follows reference 02; the window has a slot for square and oval badges.
- TJX on the film's Blender stills (2026-12-21): "the dashes looked so much more realistic than what we did or atleast the bugatti". So the plate was held against the film's aluminium still, point by point:
  - **Light:** solved lamp by lamp from the photo (`RESEARCH.md`, "The light"), and each part is lit as the driver's eye sees it, not as a parallel camera does. The plate takes the photo's contrast.
  - **Openings:** real holes with milled walls and the movement below them.
  - **Rings:** each turned ring leans, so it shines on its own side; the heat colour runs under the four steel tabs, and the ring's join between 0 and 4 is gone.
  - **Gears:** the wheels are traced tooth by tooth and turn under the cross and the rubies' brackets, whose shadow falls on them. They used to lie on top of the metal.
  - **Cover glass:** no reflection, because reference 02 shows none and one would lie over the figures.
- The black faces' ComfyUI frost is gone: asset-forge's seam repaint had left hatching in its master, and the real small dials are brushed in a sunray, not frosted (Lead · Design, 2026-12-22, took back the ruling of 2026-12-16). They come from Blender alone now: a brushed disc inside a turned ring.
- The movement, counted and measured on references 02 and 11 instead of guessed (`RESEARCH.md`, "The movement"):
  - Two wheels stand on the hub's arbor, one per hand, and each drives one side wheel at the car's 32 to 30. The wheel at 3 o'clock is gone, because the car has none, and so are the slowed turns: a fast wheel blurs its teeth instead. The right dial's wheels have 52 teeth (44 before).
  - Every hand is one cut piece with a steel rail round its white; the speed hand and both power hands have their open slot. The springs still give them their stop, but no hand is drawn past the data.
  - The hub is a turned collar with its bore, on the right dial as large as in the centre; the three small dials have smaller, darker ones.
  - The cross's windows have flat ends, and the lower openings have milled walls, a pin and a recess. The bright line that ran round every opening is gone: the edges are the cast metal's own.
  - Behind the windows: the EB monogram, the levers' toothed heads and the spring clip.
- The power scale ends on 1001, as the car's does. The tyre icons and letters stand clear of the hands. The torque hand lies under the power hand.
- Lead · Design's four answers of 2026-12-22, all in this round: the reading of which hand drives what stands as a reading; the long arms swing with their hands as sprites of their own; the white line runs from 0 to the rev hand and only the passed figures are bright; the small dials are brushed.
- The casting was retraced once more on reference 02: the step in the arch, the rails along the lower edge, milled openings, a pin and a recess in the lower right one, and turned rings that lean. The cross has the second of three brushings (medians of its four arms 0.06 to 0.13, the brush lines visible); the other two left one arm too dark or all four too even.
- orch-hypercar laid plate round 22 beside photo 02 (2026-12-22, 13:14): everything matched but the light on the two turned rings, 0.08 to 0.23 linear all round against the car's 0.03 to 0.85, and a line across each bracket tab that the car does not have. The rings' steel now changes by place (asset-forge's new `fan` key), solved from the light measured on the plain rings with all three keys: dark under every figure, the car's light between them and at the rev ring's foot. The small dials' steel is 3.7 times lighter, as the trial render came out at 0.004 linear against the car's 0.04. The line across the tabs is gone. The inner bezel is a darker polish, so the white rev line parts from it.
- **Plate round 23 (14:18 UTC)**, measured on all three keys: lit median 0.09, 95th percentile 0.55, brightest 0.71; none of 27 rev figures under 2.5:1 against its steel (31 of 33 readings failed on round 22); the rev ring's foot 0.42 to 0.43. The two centre hands are drawn 1.12 times brighter than their sprites, so their white keeps 4.5:1 off every arm of the cross (4.0 on the worst arm before). The square badge's slot is 46 x 30 px at (65.5, 55.5): Toyota's touched the window's edge on the board and now ends 10 px before it.
- **From `main`, in code:** the limiter's look holds while the engine bounces off its limiter and only the line's tip flashes (`limiter_held`, `limiter_light_on`); the top gear shows no build-up and no shift but does show the limiter; the Face light scales the plate, the covers and the prints and nothing live.
- The pre-check found the lit limiter brighter than the held shift. The white line now comes up to full at the shift point and turns red with the ring on the limiter, and the limiter's red is a little darker (light of the two pictures: 53.0k against 52.5k).
- **Lead · Design, 14:30 UTC: board v2.9d is through R0**, with changes: figures ahead of the hand 0.45, the gear white at the shift and on the limiter, the monogram stays. One last plate round for the torn corners of the openings, their pegs, the broken line on the lower rim, the flat light on the right cross and the bright tab.
- **Asset check on plate round 23 (14:36): every sprite passes, the plate goes back in three places:** the same corners; the lip round the main dial, lit 2 times where the car has 7; ruled lines on the walls of the left dial's windows.
- **orch-hypercar beside photo 02 (14:43): AHP11 yes, AHP3 and AHP5 not yet:** the left dial's three raised plates and its seventh screw, the window's rounded frame with a groove and a second ring, one arch under the window, the lower corners on the pods' own circle; and the speed scale over 270 degrees with every small print measured again.
- **Plate round 24** answers all eleven spots. The lip's light is set by place (`polar`, a new key of asset-forge's metal), measured with Asset check's own tool. The right cross gets the dash's ComfyUI picture, its brushing from the hub outwards (Lead · Design, 14:57).
- **Three faults showed on its check renders, all the recipe's own, and are gone.** A bright speck at both corners of the window: a turned lip stood 1.2 px above the window's plate. Dark spots in the corners of the openings: their slope was a share of the width, so it bent in every corner and mirrored the gap between two lamps; it is now one slope in px, polished at 0.28. A speck and two wedges at the lower openings: they now have one polished chamfer and no inner wall. The right cross's edge is a black groove and a thin polished ring, as on photos 01 and 07; the knurl was misread from the pixels of photo 02. A small light model of the edge (`tipsim.py`, half a minute) matched two renders and chose the last shape without a third.
- **First run of the code through the three bounces (16:15 UTC, head `d800ba1a`): two faults in the limiter, both in this dash's code.** Between two bounces the red line behind the hand lit up to the end of the scale: a red flash 57 to 70 px tall, 8.6 times a second. And the flashing piece was cut at the shift point: on a car that shifts 3% under its limiter, 7 of its 28 px showed beside the hand. The piece now keeps its 28 px and is white or dark all through the limiter's look, the line's light holds, and the revs' wheels rest with the light at the bounce's peak. Only the hand shows the bounce: its tip swings 17 px at 3%, under the 42 px from which a needle may rest. The board could not show this, as it has no bounce and its car shifts further under the limiter.
- **The same render showed a third one: the 6 all but gone at rest.** The car's scale of 10 puts no figure on the two upper tabs. A car with a limiter of 8,000 to 8,999 has a scale of 9, and its 3 and 6 land on them, white on steel at 1.5:1. Of four ways tried side by side, the figure is now cut into the tab and filled black, as the left dial's "1/250" is; one that only reaches over a tab's edge keeps its white and gets a dark seam. A test names the cars that have one.
- **Plate round 24, final (16:35 UTC):** the lip round the main dial is 6.4, 7.9 and 5.8 times as bright at its left as at its upper right in the three lights, by Asset check's own tool (photo 02: 8.0; round 23: 1.7 to 2.0). The outline lies on the photo's own edges, and only the declared places moved.
- **All three reviews pass plate round 24 (16:38 to 16:42 UTC).** Lead · Design, stage 4: no further plate round; the red line past the limiter stands as the photo shows it (a dated exception under RL15, because the flash ends at the live limiter), and a figure cut into a tab stays black. orch-hypercar: its four spots, in all three lights. Asset check: the plate and both covers on all three keys. Every picture of the dash has its PASS.
- **The card's time halved with every pixel the same:** each sprite is now drawn only where it holds anything. Six states compared pixel by pixel, whole frames against cut ones: identical. Whole card, 1,410 MHz: 0.15 ms at idle (0.33 before) and 0.23 to 0.24 ms in every other state (0.44 to 0.45 before); the 60-frame sequence 0.242 ms at the 99th percentile.
- **What looking at the code render turned up (16:45 to 17:00 UTC), all in this dash's code, all fixed.** On a gear change the shared 24 px entry slide, made for a gear six times as tall, took the new digit over the window's polished rim: it now stands in its place at once, as on the car's display. BOOST BAR and CARBURANT stood straight and at 7.5 px, where the kit's letter shader leaves a pale film round every glyph (its distance range is under half a pixel below 8 px of type): they now follow their ring with the car's 6.2 px caps, and no print of the dash is smaller than 8.2 px of type. The rubies were one even ring of red: they now carry the car's uneven light, read every 45 degrees on two stones of photo 02.
- **Cold blind read of the code render (16:50 UTC, packet 840932):** gear, speed, rev zone and shift light right in 8 of 8 pictures, the layout "the same" as photo 02. Every remark is answered in `D:\FH6\dashes\bugatti_tourbillon\review\code24\blind_read_840932.md`; two of the three faults above came from following them up.
- **The small dials' hands were 5 px short (17:05 UTC).** The four on photo 02 end 47.7 px from their pivot, ours at 42.5, at the same width. The board and the code now draw the same sprite 1.12 times as long; its white then starts where the car's does, and the picture Asset check passed is unchanged.
- **The code review of head `2b8db388` (17:39 to 17:49 UTC).** Lead · Design approves the look but for the shift: at the glance size it stood only 1.15:1 over the frame before it, and the second blind reader had called it easy to miss. On the first shift frame the white line now goes to full white and 8 px wide (94 to 102 px from the dial's centre), a white ring that closes. The flashing piece takes the same band, the red line's halo is halved, a red figure under the limiter's red ring turns white. orch-hypercar: each side wheel now lays its own shadow on the long arm behind it, over a soft shade under all of the wheel, so the arm is almost black beside the teeth as on reference 02 (paint blends in light in the kit and in screen values on the board, so the board's 65% is 89% in the code); the stones' glint is 0.75 at rest.
- **Second cold blind read (packet 519307, 28 pictures):** gear 28 of 28, speed right in all 25 that have one in the key, shift 9 of 9, limiter 7 of 7, 82 to 84% of the shift 8 of 8 as mid or rising. The revs within 0.3k only 20 of 28: in 7 of the 8 misses the hand stands on the very figure it points at, as the car's does. Lead · Design ruled that the figures stay at 0.45 and that the term falls; the result stands as it is.
- **Two answers of mine about the flash audit were wrong and are corrected.** I had audited 18 picked frames of the top gear bounce (39 px, yes); the whole phase is 57 px, because the power and the torque hand sweep up past each other once. And the 51 px on a car with a limiter of 5,500 are no shaking hand but the torque hand's one sweep as the throttle eases. Lead · Design (17:49): one sweep passes RL13, whose 42 px count what comes back again and again.
- **Both reviews say yes to head `20687e48` (18:39 UTC).** The white ring stands 2.0:1 over the frame before the shift at the glance size, the same as on the board; the arm beside the upper wheel is as dark as on photo 02. The logo stays softer than on the board until the kit can sharpen it.
- **The closing set of that head (18:36 to 18:49 UTC).** Six states in three Face lights, cars of 5,500 and 15,000, both limiter styles, the logo, the driver's name and both together; fifteen flash audits; the colour-vision, glance, squint and near-black views. The four goldens were drawn on lavapipe and passed a second run byte for byte. They had still shown the placeholder of 2026-11-30.
- **Other cars' marks were smaller than on the board (found 19:14 UTC, fixed 19:45).** The still of an electric car showed Rimac's mark at 37 x 9 px. The shared logo zone keeps 12% padding inside the size it is given, and the code had handed it the board's own 46 x 30 px; the test that should have caught it counted no padding. A badge now has the board's size (Ferrari 46 x 10 px instead of 37 x 8, Toyota 41 x 30 instead of 29 x 21). A wordmark is as wide as Porsche's at most and 10.3 px high at most: the board's rule allowed 13, but no board had shown one that tall, and it would stand 2 px under the speed. The test measures all 91 marks as the zone really draws them. Porsche alone, Porsche with the driver's name and the name alone are the same byte for byte (54 pictures): `renders\P6_marks_five_cars.png`.

## 2026-12-22 19:55 UTC · TJX does not accept the hardware; the film is the target
- TJX saw the live bench on the screen and wrote to the Project Lead at 19:52: "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners". No panel runs on `388a01f1`; the passes on plate round 24 no longer count.
- Side by side at the same size (`D:\FH6\dashes\bugatti_tourbillon\look\tjx_2026-12-22\live_and_film_same_size.png`) the film is dark metal with light that changes across it and thin gleaming edges; ours is an even light grey sheet. Lit part, median and 95th percentile: ours .084 and .643, the film .034 and .257.
- **What went wrong:** we measured against the photo of the real car and lifted the plate's brightness to it. The film kept the metal's own contrast and stayed dark. Every single check passed, and nobody laid the running dash beside the film at the size TJX sees.
- The live bench of 19:50 does not count either: another chat's test ended its first run after 32 of 60 seconds. It runs again on the final head.

## 2026-12-22 20:00 UTC to 2026-12-23 · The film's own hardware
- **The recipe became the film's set.** The Project Lead's order (20:01 UTC): the plate out of the film's scene, the hands, hub and stones as layers of the same scene, the ring lit as a lamp over dark metal, no even outline. A script lists our set against the film's part by part (`parity.py`): 103 still parts, wheels, brackets, hub, hands and all nine lamps are the same.
- **The first proof beside the film has the Project Lead's yes for the metal (20:58).** Two things had made ours grey: the light lifted three times under a ceiling, and an exposure two stops brighter with metal painted dark to match.
- **A turning part carries its highlight round when one picture is turned.** So each was taken under still lamps: hands at 48 angles, wheels at 8 and 16, two neighbours blended in the dash. One Blender run takes 299 pictures (14 minutes on the card); a stamp of the script skips the ones already taken.
- **The wheels got the film's teeth and our own drive:** 40 on the arbor, 30 under each stone, the two in mesh against the revs, the two that stand clear with the speed. The two arms, the levers and the EB monogram are not in the film's set and are gone.
- **The rev ring is lit on its own polished lip,** four times its metal's light, instead of by a drawn white line. At the shift it is still the full white ring of 8 px.
- **The outside frame became a choice** (TJX, 22:05 UTC: "always keep as an option"; Lead · Design, 23:57: "Frame off takes away the outside frame only"). A first draft cut the dials out of the finished plate and showed raw edges; the set now has a half-round rim for each dial, of the casting's metal.
- **Over a dimmed car display its own dial showed through the casting's four openings.** They are black now, and so is the gap round each dial.
- **TJX's pearl logo stands in the window of every picture** in Porsche's place; in the game the logo follows the car.
- **The step to the shift, measured with Lead · Design's new check (2026-12-23, 01:38):** 9,520 px of the 4K picture change by 1.5:1 on the shift's first frame (4,000 asked), the ring by 2.6:1. The shift is the brightest picture (26.8k against 24.4k on the limiter). On the limiter only the 28 px flash, 20 px tall; no red flash.
- **The window's figures have the car's round ends (01:51 UTC).** Speed and gear are in Barlow Condensed SemiBold, the condensed cut of the dials' own family, in place of Saira Condensed Bold (the lettering plan of 21:39: "Way better font"). The plan asks for one figure every 0.58 of its height, read off photos 01 and 09, which look at the window from the side. On photo 02, straight on, it is 0.64 (155 of 242 px at 7x), and at 0.58 two 4s would touch. So it is 0.64.
