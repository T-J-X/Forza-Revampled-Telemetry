# FaradayMandala: history

Rule: this log is append-only, dated and oldest first. From 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) owns this file and adds an entry at every milestone: a board version, a render version, a review, the panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-28 · Origin, catalog row and scaffold
TJX, 08:20, on the three liquid-metal directions the `KineticLiquidMetal` thread proposed: "Let's have all 3 as seperate clusters" (CATALOG.md); on a card TJX put the Faraday mandala in Abstract. The code re-cut added it as a scaffold, first with `OilSlickChrome` (`ce6ec0cc`), then as catalog row 73 once `OilSlickChrome` was dropped (`ddb921df`; docs/PROGRESS.md decision log). CATALOG.md's "Start first" line put it before every other startable dash.

### 2026-11-28 · Pre-build kit
Computed liquid-metal kit from measured optical constants: studio environment and band, mercury and chrome matcaps, mercury Fresnel table (`ee32b116`; re-rendered in batches `e59abb14` and `ecc75e5e`; build number fixed to #73 in `0ca5a582`).

### 2026-11-28 · Thread start and step 1
Thread `Build FaradayMandala dash`, branch `claude/project-thread-hqrmcu`, draft PR #25. Step 1 research: the laboratory Faraday-wave photograph as the benchmark, the physics, a maths check, board ideas (`2204ac1a`); the render path on a kit standing-wave metal surface, requested from and merged into the kit (`main` `266f471`, PR #26; `2d08efb4`); the cylinder count found in the FH6 packet and decoded on `main` (`60c99c9`; `f566d5de`); motion study of the limiter chaos and the gear-change flip, chaos brightness checked, the idle Bessel mandala ruled out because `CymaticResonanceField` owns plate modes (`b1f181eb`, `50fafe2e`, `1e34dd52`); the ring light computed and added to the kit (`main` `295eb41`, PR #39; `8714a325`, `3a614fbf`); per-engine zoom, review states, lamp-count study, slope table and unit-test plan (`77401de4`, `decd6ce5`).

### 2026-11-28 · Board settled
Penpot page `07 · FaradayMandala`: the brief's Ø760 dish did not fit the 1440×560 envelope, so the dish is Ø406 liquid metal with a chrome lip to R 216, a lamp band R 222–238 over 270°, numerals 0–8 at R 266, 11 lamps at y −306, the gear and speed flanking the dish (`ce2a431d`).

### 2026-11-29 · First build and fix rounds to v5
First build with the Faraday-wave physics, the Blender dish hardware and the ComfyUI opal frost (`b45db0a2`); frozen direction-check expectations (`2cc55023`). v1: the gear moved from Exo 2 to Saira Condensed 700 (the kit loads only the variable font's 400 instance) (`fb15e174`). v2–v3: a key light that lit the flat mirror grey at idle replaced by a stroboscope key armed only while waves stand. v4–v5: the lamp bloom halo replaced by a tight glow; the dish's 30 Hz flicker on the limiter bounce fixed by a 60 rpm backlash (`4b130b51`). v5 GPU p99 0.225 ms.

### 2026-11-29 · Cold reviewer at the direction check
Packet seed 7319: first the dish's pattern, second the gear, third the speed; recognition "don't know"; blind read 8 of 8 for gear, speed and zone. Findings accepted: the dish brighter and busier than the gear, reading as tiled wallpaper of hooks; a flat grey disc where the regrowth front left the centre flat; the arc's shift colour lingering after the limiter; no red zone on the scale. The fixes were written into `mod.rs` but not built (`ac39f6bd`, `7bad6a64`). Paused for usage staggering (`4035161b`); the six panel seats were stopped before answering.

### 2026-12-01 · Builds v6 and v7
Resumed. Merged `origin/main` (`811b05f4`); the fixes built and tested (17 passed, clippy clean). v6 clipped the dish (p95 1.0, contours pure white, the limiter ring yellow) because the kit scales a `RingLight` by the metal's `env_gain` of 16. v7 divides the ring's radiance by that gain: dish p95 0.57 at cruise, 0.38 at the limiter, 0.59 in drift against the gear's 0.92; only the lamps flash; GPU p99 0.225 ms (`a0eb0b82`, `652053cf`). The light-levels note went onto the Penpot notes board (`cc2c1e05`). Cloud spend is not recorded in the handover.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`, crop of 2026-11-29 (before v7): the centre disc a clipped white cell pattern with jagged dark shapes, the brightest thing on the dash and carrying no reading; a full-white disc of that size would trip the OLED's brightness limiter and glare in a dark cabin; gear and speed unstyled text either side of it. TJX, 2026-12-01, on all threads: "Seriously make sure all threads are correct alot of work looks like shit" (same file).

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote AGENTS.md, SKILLS.md, HISTORY.md and TASK.md from the sources named in them, on TJX's request: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\faraday_mandala\` from the local work found: the dash worktree `%USERPROFILE%\Documents\fh6-worktrees\slot-3-faraday` (research and references, runtime assets, masters, renders under `mockups/`, `main`'s goldens), into `research\`, `masters\`, `renders\` and `review\`. Nothing was copied from Google Drive (not mounted).

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\faraday_mandala\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\faraday_mandala\research\references\`, and everything else to `D:\FH6\dashes\faraday_mandala\masters\google-drive\`. On Drive the folder held: `comfyui`, `hardware_beauty_0_preview.png`, `hardware_beauty_1_preview.png`, `hardware_beauty_2_preview.png`, `hero_faraday_mandala_hardware`, `penpot_board`, `prebuild`, `references`, `textures_faraday_mandala_opal_frost_neutral_b133425b3a1b_preview.png`, `textures_faraday_mandala_opal_frost_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Direction check: six-lead panel, go with changes
The six seats (design director with the 3C hat, HMI/UX, research scout, technical artist, Rust systems, QA) and the checker ran once on v7; a first launch died in the ECONNREFUSED outage before any seat answered and was started again on the same briefs. Every seat found the flat metal lit grey (the key light armed through the flip and the regrowth); other confirmed findings: the "4 CYL" default shown as fact, no resume guard, the band and dish outweighing the lamps at the limiter, the red stages too dim (protanopia), grey hardware (lip, diffuser, lamp caps), the frost tile's seam cross, rustfmt. Decision: go with changes (`3e0beac8`). The Abstract orchestrator's milestone review on v7 is answered in the handover.

### 2026-12-01 · Fix round 1 (v8 to v10)
Board first (gear and speed to ±430/440, the logo zone 320 × 56, a fix-round note on the notes board). Code (`6145b007`): the key armed by the slope actually drawn, the gear change as a flip through flat then a regrowth from the rim (no cut), a resume guard, the lamp row leading at the limiter, the strobe's off phase dark and the house breath under reduced flash, "CYL" only when the count is known, the hood envelope, new tests. Assets (`15b6569b`, `49784557`): the plate re-rendered on the cloud lane four times to the static cap (smoked PMMA lenses, spun chrome lip under a strip light, a procedural opal diffuser; the ComfyUI frost retired), the plate's frame trimmed to the envelope, the swing plates handed over to the nearest azimuth, a sharper metal (roughness 0.015) and a lower key share so the flat metal is near black (median 0.0033), hot lamp cores. v10: gear 14–19:1, speed 9–10.5:1, lit lamps 5.0–5.4:1, response 4.9–5.1:1, only the lamps flash, plate p95 0.185–0.188, GPU p99 0.175 ms. Merged `origin/main` (`5c60bdbe`).

### 2026-12-01 · Design sign-off board and fix round 2 (v11, v12)
TJX's design sign-off board reviewed v7 once: "DESIGN SIGN-OFF FaradayMandala: no", 45 confirmed findings (issue #109). Board first (scale ticks, the "RPM ×1000" legend, the lamps' zone, a wider redline, the lamp row 4 px lower), then code and a fifth plate render (`0fb451c2`): the band at one luminance below and at the shift rpm under the lamps, the unit centred on the digits, the response only with a known count, catchlights on the lit lenses, a feathered band end, regrowth 0.25 s. Goldens written on WSL lavapipe, checked twice, rewritten byte-identical (`3bc3e32c`). Live bench: own share −0.042 ms p50 driving, 0.036 ms dimmed (`de266e53`). v12 rendered at that head and sent to the board for its one check; each finding's outcome is in the handover.

### 2026-12-08 · Board re-check, fix round 3 (v13), new kit, goldens
The design sign-off board re-checked v12 once (#109): 20 findings done, 23 open, one regression (R1, the unit 44 px off its digits). Board first, then code (`00a23a45`): the unit right-aligned to the speed's last digit, the band and the glints lower, a wider redline and zone, larger labels, a tighter lamp glow, regrowth 0.15 s; RESEARCH.md: the threshold 0.32 g from arXiv v3, dead figure links removed, reference pages R1–R8. Merged `origin/main` with the kit's mirrored-plane fix `0eaa43c1` (`08558637`). v13: GPU p99 0.210 ms; gear 14.3–19.3:1, speed 9.0–10.5:1, lit lamps 5.5–5.8:1; at the limiter the lamps lead the band (0.230 against 0.207); only the lamps flash. The first golden run of the day wrote nothing and still exited 0 (WSL's default user had changed and cargo is root's), so the job ran again as root: written, checked twice and rewritten byte-identical (`3d1209b7`). The five board exports went to `D:\FH6\dashes\faraday_mandala\boards\`. Item 5's last tests (the engine pre-flight and the onset's 2% guard) added; 27 tests pass.

### 2026-12-08 · Closing panel on v13, merge held, fix round 4 (v14)
The closing review, the six-lead panel and its checker ran on v13 (`a085c0ab`): 46 items, the confirmed ones listed under `## Review panel`. Under TJX's rule of 2026-12-08 (no merge while the panel reports hardware or material gaps as not fixed) the merge is held for fix round 4. Board first: v14, then v14.1 in Penpot, which answers the shared-skeleton finding (TV6) with the benchmark's own layout: the gear in the dish's still zone (R 90 easing to 120, cap 116), the 11 shift lamps on a crown at R 298 over the dish, the rpm and the speed in two pods joined to the dish by necks. The recipe gained the crown, pods, necks, smoked windows and a cross-grain softbox; the cluster code moved to that layout, the band to the palette's primary at 0.32 added over the opal and on the lamps' shift frame, the kit's `StrobeClock`, a catchlight that turns with the virtual light, the redline outside the ticks with round ends, the bands from idle to the shift point, and no flip out of neutral. RESEARCH corrected where the panel found it wrong (the reference set holds no twelve-fold photograph; B1 to B3 and L1's lamp counts unverified; σ a design value; rows not built marked so; §6 items 13 to 17).

### 2026-12-08 · Fix round 4 finished (v14 to v14e)
The left pod's window mirrored a hard streak across the rpm digits (4.3–4.6:1); an etched anti-glare coat in the plate and a 75% smoked tint in the cluster lifted it to 5.7–6.3:1 (`d14ca8b1`). The first ComfyUI asset to ship: an SDXL macro of acid-etched glass (seed 73307), made neutral over a local window and mapped into one quadrant of the tile, clear of the seam-repaint cross, gives the opal diffuser its grain (`053cbee1`); the neutraliser moved from bosch_ddu into the shared `hero/texture.rs`. Goldens on WSL lavapipe twice and byte-identical (`9f37516b`), the live bench again (0.043 ms driving, 0.104 parked), and every confirmed finding of the first closing panel listed with its commit in the handover.

### 2026-12-09 · v14f panel, STOP, RESUME, fix round 5 (v15)
The six seats ran in parallel on v14f, then the checker: 55 findings, most confirmed. The Project Lead's STOP held the merge; its RESUME asked for every confirmed finding fixed, the visible ones board first. The plan went onto the notes board, then the code and plate changed. The changes: the rev limiter is the dish's own lamp ring, steady at the shift point and strobing only on a 0.985/0.975 limiter latch. Lit lamps are emission inside the rendered lens. The band dims from the shift point. The lattice is 18.5 cells at max rpm instead of 11 (the brief's 21-cells rule over the real Ø406 metal). The pods are narrower and softer, with near-black windows and gunmetal bezels. The scale marks are clear of the necks, which now have joints. The type is heavier. `figure_zone` is in, and the matrix row is fixed. Three etch seeds all failed KPR8 in the shared upscale and normalisation step, so that finding was stopped as a fix loop and reported.

### 2026-12-09 · v15 panel, PAUSE, fix round 6 (v16)
The v15 closing panel confirmed 54 grouped findings (`HANDOVER.md`, `## Third closing panel`). Fix round 6 changed the kit: `RingLight` gained a soft arc edge and a base glow. It also changed the dash: a live rpm units digit with 60 rpm hysteresis, the band stepping down in build-up and at the shift, the neck numeral left out, a ×1000 legend, pods at x ±624, regrow 0.3 s, both band ends feathered, a flat surface when there is no range above idle, a zoom cached per car, and no scale in the hood view. The plates changed too: a spun crown round the dish centre, a softer lip chamfer, and the etch as an untiled patch. The Project Lead paused the round at 14:05 UTC (plan in TASK.md, `b7a85301`; uncommitted work backed up to `D:\FH6\dashes\faraday_mandala\wip_round6\`) and resumed it at 14:18 UTC ("get the queue moving"). Superseded etch masters moved to `masters\comfyui\rejected\` by seed.

### 2026-12-09 · v16b and v16c: the upshift and the band levels
The v16 render showed two faults. The dish went dark through the upshift, and a lit build-up lamp tied with the band at the glance (0.244 each in state 04). v16b started the regrowth front half its width inside the rim, over 0.2 s, and set the band to 0.42 in build-up and 0.34 from the shift. The crown's spun grain now turns round the dish centre. v16b lit frames 45–47, but 43–44 stayed flat. A frame-by-frame trace through the review telemetry found the cause: the flip scaled the waves' height through 0. v16c slips every wave's phase by half a wave instead, so the pattern turns into its negative at full height (RESEARCH §9, build departure). Board note first both times. The goldens were rewritten on WSL lavapipe for v16b and are unchanged by v16c. `ValkyrieLmp1` fails the full golden run on `main`'s code (reported).

### 2026-12-09 · v16d, the v16d closing review and panel, fix round 7 (v17)
v16d starts the regrowth front at 0.55 of the metal's radius, so no frame of the upshift falls under half the lit share it had before the change (frame 44: 50.5% against 37.5%). The v16d closing review (`22edee6a`) had the cold reviewer read 8 of 8 glance frames right. The goldens were written and checked twice on WSL lavapipe (log `goldens16.log`, kept on D:). The six-lead panel and its checker (`02ce095f`) held the dash for fix round 7, on 13 visible gaps. The lit lamps sat under the speed at the glance, and the opal diffuser could not be named. The necks, pods and spun parts read flat, and the windows were grey under painted black. The limiter red washed to salmon, the label grammar differed between the two pods, and there were stray contour fragments round the gear. Fix round 7 (v17) went to the board first: notes, plus red markup on the v16 boards, exported to D:. The code changes follow:
- a saturated lamp body with a small hot core;
- build-up lamps held just under the shift colour's own luminance;
- digits stepped down to 0.5 while a lamp is lit;
- the band's hot middle keeps its hue;
- "RPM" inline after the rpm digits;
- the still zone's ease spans a wavelength;
- the packet's cylinder count no longer printed.

The plate also changes: bevelled necks and pods with the necks' grain, piano-black windows, a lighter opal with a stronger etch, and a smaller, stronger grain softbox. The record fixes (RESEARCH departures 22–24, `optics.md`, the handover's requests and notes, README boards, ledger licence) go into the same round.

### 2026-12-09 · parked
The Project Lead parked fix round 7 at 19:00 UTC until the weekly usage reset (2026-12-15 13:00 UTC), unless TJX overrides. Weekly usage stood at 86%, and TJX's order puts Motorsport and Liquid Glass first. Parked at the round-7 code and recipe (`b574f938`, tests 46 passed, clippy clean). The v17 plate was not rendered: its place in the local queue was cancelled. The 13 confirmed gaps of the v16d panel, each with its fix and owner step, are in TASK.md.

### 2026-12-10 · fix round 7 resumed and built (v17 to v17g)
TJX overrode the pause ("Yes, use it. Use everything you can right now."), and the round resumed at 03:20 UTC.
- The v17 plate rendered on the 3070 Ti, and Tools · Asset check passed it.
- v17b to v17e tuned the levels at the blur gate. The lamps lead speed and rpm in every lit frame (0.258–0.291 against 0.218–0.254), and the band head holds 3.1:1 or more over its smoked channel.
- The scale numerals keep 8 px from the lamps.
- v17f and v17g step the key light down in the hexagon band (0.75) and the square band (0.92). The bolt-head glints and frame 14's white dot matrix are gone. The hex outline stays, as the research's 5° facet.
- Merged `origin/main` at `979b2515`.
- Goldens on WSL lavapipe were written, checked twice and rewritten byte-identical (`0a9b0114`). The full image run fails only `ValkyrieLmp1`, as `main` does (request 12).

### 2026-12-10 to 2026-12-15 · Fix round 8 (v18 to v18e)
The v17g panel held the merge on six visible gaps (V-1 to V-6), code items and record items (`HANDOVER.md`, `## Fifth closing panel`).
- The shared `ShiftLights` release now lands on 0, with an optional zero release that this dash uses. It went to `main` on its own branch first (draft PR #131). On the way, the BoschDdu race goldens were rewritten on WSL lavapipe (PR #132, merged at `7c4c3b6c`).
- Code (`35b2f7ec`): `update_split` with the 120 rpm shift hysteresis, rpm hold 100, the speed over the rpm under lit lamps, the still-zone ease up to 3 times its width, reduced flash latched per flip.
- Plate v18 (`a496722c`): flat smoked lenses, a mirrored strip for the right window, lip strip 0.022. Tools · Asset check sent it BACK on the lenses (a crossed X). Plate v18b (`37839364`, coat 0.25, height 3.2) passed (Check 3).
- v18b and v18c (`c560992e`, `3b62e98d`): smoked lens interiors and one small key-side glint per lens.
- v18d (`7afc9ba8`): a black veil over the still zone's ease; no closed ring or fragment on frames 02, 12 and 14.
- v18e (`0c406184`): the key light off. The twelve-fold mix of the pulls still put a glint at 1.0 on every cell, and the metal's peak is now 0.41 in every frame.
- Merged `origin/main` at `b8008173`. The closing review v18e is in the handover. The cold reviewer ran on the final build (packet 1816).

### 2026-12-15 · Gate round 1 (v19 to v19c)
Orchestrator · Abstract's gate on `9556b168` said GATE NO, with six items before the panel (R2 to R8).
- v19 (`899b95d0`): the rpm's wavenumber slews, so no crest passes a point of the metal faster than 2.5 a second. The opal is milky: less smoke, a milk ring, light scattered past the band head, and the band at 0.45. The units are larger and heavier. preview-export renders the parked, dimmed frame (0.275 ms GPU).
- v19b (`c3fe4ad1`): the wavenumber snaps at the shift point, so the dish stands still through the limiter.
- v19c (`eb0fbee2`): the print ink at 0.195, the legend at 22 px and weight 0.8, and the numerals at the print weight.
- The faster-than-3 Hz area is within the limit (15065 of 21526). The strip-height line over the whole second stays no (129 px of contour sparkle in the pulls) and is reported.
- RL16 was checked on renders at 4,500 and 12,000 rpm limiters. RL17 is NOT ASSESSED, because `Signals` has no top-gear or EV flag.
- Goldens on WSL lavapipe (`59837a9a`), the workspace gate (fmt in `3225a5a1`) and the live bench (shares of 0.039, 0.100 and 0.139 ms). READY FOR GATE was posted again.

### 2026-12-15 · Round 10 (plate v19 and v19b, code v20 to v21b)
The re-panel on `f58ac408` said not ready to merge (`HANDOVER.md`, `## Review panel (re-panel on f58ac408 …)`).
- Plate v19 and v19b: anti-reflection black-glass windows, flat smoked lenses in black chrome bezels, a cooler milky opal under etch v3 (seed 73527), the hero sky off the mirror direction, highlights rolled off under 0.35. Asset check: Check 4 BACK, then v19b PASS (Check 5).
- Code v20: a broad key on the wave flanks with a meniscus crescent (G11, G12), the limiter's cut to a flat black mirror held 0.4 s (G2, RL4), no snap at the shift point and a 4 Hz crest rate (G3), and the record items.
- The verification on `79272e39` stopped on one failure: the cut killed the pull after the upshift. v21 (`a8137658`) ended the cut on a gear change; the render showed it did not reach the sequence, and v21b (`7bc2f6b4`) tied the hold to the gear it was hit in (`cut_gear`). The second pass (`433489da`) passed: render, goldens twice byte-identical, workspace gate, dash_gates, live bench.
- The cold reviewer read the 11 lamps as a separate row of dots. TJX asked in the thread: "Isn't the Rev counter the animation ?" Lead · Design ruled A (lamps go) under the rev-limiter law.

### 2026-12-16 · Round 11 (board r11, plate v22, code v22 and v22b)
Orchestrator · Abstract's ROUND 11 GO (08:20 UTC) on Lead · Design's ruling A.
- Board r11 (`516d8991-3899-8088-8009-1aba0f0597de`): rest, build-up, shift, limiter on and off; P1 posted, R0 row 08:05.
- Plate v22 (`945a3550`): the crown, the lenses and their bezels leave the recipe. Asset check PASS (Check 6).
- Code v22 (`c610483d`): the band is the one rev instrument: held under the shift colour's light in the build-up, the steady shift colour from the shift point, white-hot on the limiter, and only its last 9° at the limiter end strobes, white with no glow (departure 29).
- The v22 render's held shift flashed over a quarter of a 10° field in the waves: the ring the metal mirrors had lost its 0.7 and 0.40 steps. v22b (`e06a7480`) put them back, as the board shows.
- The 27-frame limiter hold (held frames 45 to 71): only the strobe segment flashes, 617 px at 10 Hz, 3 on and 3 off, 27 px tall, no red, nothing between 3 and 6 Hz. Over the one second of held frames 12 to 71 the WCAG count is yes (worst field 1,115 px²).

### 2026-12-16 · Gate round 11 (v22c, v22d, v22e; plate v22b)
- The gate on `b4e2c496` said NO with four findings: the held shift flashed in the metal (GF1); the amber mark and the chrome lip stood over the static cap (GF2); the dimmed CPU share was 0.365 ms (GF3); and the band's glance zones were short at the build-up and at 04 (GF4).
- v22c (`e9fa613b`): the metal's wavenumber holds while the shift is held, and the stage mark sits under the tick cap.
- v22d (`2dd67095`), with plate v22b: the lip's highlights are rolled off under 0.17 (Asset check Check 7 PASS); the build-up middle is 1.8 and the shift middle 0.66.
- GF3 was not the frame-rate gap. The control run at 240 Hz packets kept the share at 0.37 ms. The cost was wgpu encoding the mercury's glass layer and mirror mip chain: 7 passes a frame, parked included.
- v22e (`1a07ab67`): a flat, unlit metal is drawn as a black fill. That leaves 3.3 passes on a parked car, goldens byte-identical, and shares under 0. (The render comparison was void; see 2026-12-22.)

### 2026-12-16 · Car-aware revs adopted (v23)
- Merged `origin/main` (`702f7df8`), with TJX's car-aware revs. The arc and its marks now run to the car's own limiter, and top gear (`no_shift_cue`) shows no stage and no shift colour, while the limiter still strobes. (The render comparison was void; see 2026-12-22.)

### 2026-12-22 · Render evidence corrected (`6da2adaa`)
- The v22e and v23 pictures had been drawn by the v22d exe: `cargo build` with `--bin` skips every other package. Redone with a real build: 150 of 161 pictures are byte-identical to v22d, and 11 idle pictures change by one level of 255 in one or two pixels. A parked car draws 9 instead of 14 (0.187 ms). Two GATE YES were withdrawn.
- Merged `origin/main` (`d8f9a89e`) and `check.yml` (`1c2336d9`). GitHub's Windows machines ran the workspace gate: green.

### 2026-12-22 · The limiter look holds through a bounce (v24, `5884cee2`)
- Gate finding GF5: an engine that bounces 3% or more off its limiter would have flickered the whole band between orange and white. The band, the metal's cut, the held rpm and the digits now follow the kit's `limiter_held` (0.5 s, ended by an upshift); only the strobe follows `on_limiter`. The dash's own 0.4 s timer is gone.
- The band's end follows the driver's limiter style: strobe, breath or steady.
- `preview-export --bounce PERCENT` writes a deep-bounce sequence for the flash audit.

### 2026-12-22 · The rpm of a car that revs past 10,000 stays in its window (v25, `90e256ad`, board r12)
- Found by looking through the 12,000 rpm review set at 1:1: the first of five digits stood on the pod's frame. It dates from v17, when "RPM" moved behind the digits and the fit test did not follow.
- Such a car now has five fixed cells at cap 40, centred; every other car is unchanged. The test measures the label and the digits in the real font.
- Lesson: look at every extra set (4,500 and 12,000 rpm, no assets) at 1:1 in each round, not only at the four states.
- Green on GitHub (`6690997c`, then `b87011db` with `main` merged in). Every picture but the 12,000 rpm set is byte-identical to v24.

### 2026-12-22 · The metal is drawn anew before the gate (board r13)
- Three panels had sent the metal back for "hooks" and "nuts". Counted beside Fig. 1a of Kudrolli and Gollub, the largest joined piece of light holds 0.60 of all light in the photograph and 0.02, in 109 pieces, in v25's cruise. Orchestrator · Abstract let it in before the gate on six terms (`TASK.md`).
- The cause was the light, not the waves. A thin ring lamp and a key light at 42° draw contours round each cell. A filled lamp head straight above, as in the laboratory, is mirrored wherever the metal is nearly level: the web between the cells joins, the flanks stay black, and each cell keeps one small dot.
- A soft panel off the zenith, tried first, makes balls or grey pads of the cells: every slope that faces it lights up.

## 2026-12-22, the specialist's pages

- `AGENTS.md`, `SKILLS.md` and `TASK.md` were written new on `main` (`7ac3db52`) and replace this branch's versions (merge of `97d7bf02`). The old task log, with rounds 10 and 11, v23, v24 and v25 step by step, is in `git show da69e2aa:crates/fh6-clusters/src/clusters/faraday_mandala/TASK.md`.

### 2026-12-22 · Board r13 passes, and the new metal is code (v26)

- R0 is yes twice, with the brim (variant B): Orchestrator · Abstract at 14:07 UTC with four conditions for the plate and four for the code, Lead · Design at 14:21 with two changes. Both are in: the two lights of the metal run softly into each other, and the orange gets brighter along its own hue, never towards white, where it turns pink and has passed the alarm red.
- The first cure for the hooks (a lamp in the middle of the metal's picture) made a new fault: level metal is then the brightest, and the dish flared to twice its light as the throttle closed. The lamps now go out with the waves. Lesson: look at the frames between two states, not only at the states.
- At 4 crests a second, right for v25's thin contours, a first-gear pull flashed over twice the allowed area in the new net (computed). It is 1.6 now.
- Brands within 60° of hue of the shift orange, 17 of 37 with Porsche among them, build up in the family's pale blue (Lead · Design, rule G). The shift is the family's on every car (rule F).
- The recipe of plate v23 is written: black acrylic for the band, a lathed lip, crowned pods, dark joints at the necks, the brim as a plate of its own, and the lamp the metal mirrors. `main` (`cee624a3`) is merged in.
- The scale's "8" touched the amber mark on the review car, in every version since the marks came. It showed at 1:1 on the first cruise with the final plate. The numerals now stand a fixed 10 px clear of the marks and the necks (board r13b; 3 px at first, 10 since stage 4). Lesson: look at the print on a second and a third limiter, because the scale moves with the car.
- Plate v23, the brim and the lamp passed Asset check (16:01 UTC, Check 8) and Lead · Design's stage 4 (16:02 UTC). Stage 4 found single lit pixels of the metal on the brim's inner side: the black middle ended at the brim's own edge, where the brim is half transparent. The metal now ends under the brim's opaque middle. Lesson: a part that hides an edge must be opaque where the edge is.
- GitHub's first golden run of v26 was red for twenty pictures of four other dashes. It looked like this branch's change to the kit's ring light; a trial on lavapipe with both shaders cleared it (the same bytes). All dashes had shared one sheet of letters in the test, and this dash's numerals had moved the others' letters. `main` gives each dash its own since `8f974ca6`. Lesson: test the suspect alone before rewriting it.
- The second golden run was red too, for this dash's own four pictures, by 4 to 13 pixels of one step. They had been drawn with this dash alone. Something the kit keeps from one dash to the next rounds those pixels the other way; its work textures, which only ever grow (`ensure_targets`; confirmed by PR 251, nine dashes had it). Drawn after another dash they are GitHub's bytes. Lesson: draw a golden in the order the judge draws it.
- The gate sent the build back for one number. The metal mirrors the band's colour, and the shift's orange has less than half the light of the pale blue before it, so the dish fell back by an eighth on the frame the shift came on and the limiter was the brighter picture. `SHIFT_LEVEL` went from 0.9 to 1.13. The comment beside the old number said it held the light; nobody had measured it. Lessons: run the pre-check's own commands on the build, not only on the board, and let a test hold what a comment claims about light.

### 2026-12-22 · The digits on the limiter, and tidy comments
- The flash maps of the 3, 5 and 8% bounces marked three of the rpm digits: they changed up to 30 times a second. Lead · Design let them rest on the peak, as a needle does (RL13, note on rev figures): only while the limiter look holds and the throttle is over half. They let go on the frame of a lift or an upshift. In the new maps only the strobe's piece of the arc is marked, 473 px² where 21,526 are allowed.
- Lesson: audit a bounce over its own frames (12 to 41, 42 to 71, 72 to 101). Windows of 60 frames take in the ramps, and the speed's last digit looked as if it flashed.
- The comments in `mod.rs` and `physics.rs` had grown into a second history: rounds, findings and seats from v14f to v27. They now say only why the code is as it is. The rounds are in this file, the findings under their panels in `HANDOVER.md`. Numbers that lived only in a comment: the regrowth from outside the rim left frames 43 to 46 flat (v16), from the rim it left frame 44 11% lit (v16c); the crest rate was 4 a second from v20 to v25; the printed units read 2.2 to 2.3:1 at a light of 0.19 (v18).
- `cylinders_known` took the packet's count and ignored it. It takes the setting alone now.

### 2026-12-23 · The housing's border and its light
- Beside the film the housing read as a tube: a plain roll gives one soft line of light. The film's housing has a rail 2 px high and a groove inside it along its edge, so three fine lines run round it. `cast.rs` has that border now, 5 px wide, over a round shoulder that starts at 32 degrees. As wide as the film's (9.5 to 11 px) it left no face on housings this slim.
- The light was weighed instead of tried: each light drawn alone with `asset-forge --sketch`, added up in linear light before the roll-off, and the sum checked against one real sketch (within 6%). Three of the four big soft lights round the dash went: together they gave the housing one even grey.
- The recipe refused the first real render: p95 .203 where .20 is the limit. The lamp beside the left display put .52 on its edge before the roll-off, the sketch had said .15. `ggx.py` calculates the edge's reflection of every lamp where it really stands and meets that render within about 20%; the new powers come from it (the lamp at the left display 5.0 to 1.2, the one under it 1.8 to .72, exposure -3.96 to -4.14).
- Lesson: a sketch shows shape and direction. Weigh a lamp that stands near the metal on a Blender render.
- Lesson: when light will not land where the reference has it, look at the shape first. Twelve mixes of light on the plain roll could not do what the rail did at once.

### 2026-12-27 · r14B tube and lettering checks

- Kept TJX’s 65 test lines from `c0d703f9` unchanged in `light_tests.rs`. Its parent `d62f1e6f` and signed `7b2a3ed1` had the same test file. No runtime or plate changed.
- The independent readback counted 21,428 opaque pixel centres in the full annulus and summed linear R 8,840.88161 and G 4,445.65502. Recheck the opt-in test with `FH6_FARADAY_LAMPS` pointing to the private 1400 × 560 `lamps.png` from `64da87dc`. Verify SHA-256 `4096e6ecd056960b8f1429653552756fac8503b4bdd7648f8f6866aa6d588d0b` before and after. Count the hot part once, using (R−G) × body light + G × hot light. This equal-area check covers the family and 37 brands. The moving, composited arc still needs review.
- The recovered idle and cruise 32 px samples at (2156,1828) amber and (2092,1972) red measured 2.35:1 and 1.94:1. Even on black the same p95 values could reach only 2.90:1 and 2.89:1. The separate lit endpoint probe at (2076,1956) measured 2.25:1. Keep these probes distinct from the 23 December sheet.
- With the proposed Jost 600 caps, 4, 8, N and 10 clear the R93 edge by at least 15.79 px in the font outlines. With Jost 500 at 44, a 12 px gap and Plex Condensed 600 at 26, the reading `24440 RPM` needs 287.09 px in 274. Reusing the unit shrink would take its cap down to 12.52. Keep the current faces until the paired board shows the fit.

### 2026-12-28 · r14B rods and the white endpoint

- Rechecked 24 archived native capture hashes. The recorded inputs matched seven changed images at `64da87dc` plus unchanged shade from `d62f1e6f`. The 23 December sheet and original boxes remain unverified. The earlier ground estimate of .048 came from the reported .13 rod light and contrast.
- At idle and cruise the 32 px boxes read 2.350:1 amber and 1.945:1 red. At 8,680 rpm held, amber read 4.137:1 in both phases. Red read 2.782:1 with the strobe dark and 3.158:1 with it lit. Its dark p05 and lit p95 landed on the white arc. At 60, 120 and 144 Hz the endpoint changed 83 pixels in the red box, zero of 336 sampled red glass pixels and zero of 3,141 amber. The separate lit endpoint box read 2.247:1.
- Eight red glass samples exceeded .20 before tint. Across all six stills no sampled rod pixel stayed static. In a separate numerical experiment, capping every adjustable glass and tint pixel at .20 with surrounding light fixed allowed 3:1 in the amber box but fell short in red. Allowing ten more edge pixels brought the mixed red box to 3:1 only by counting amber. This bound depends on the footprint. The motion audit, film comparison and Asset check stay open.
