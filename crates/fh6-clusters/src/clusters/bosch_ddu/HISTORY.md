# BoschDdu: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Named a pattern-setter
The catalog of 29 rebuilds and 19 new concepts names BoschDdu one of the pattern-setters (`docs/PROGRESS.md` decision log, 2026-11-21).

### 2026-11-22 · Catalog row and scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness).

### 2026-11-23 · The v2 dash
Commit `bcfe234e` "BoschDdu: Race Dash pattern-setter cluster": the carbon-surround dash with alarm lamps and an event page, built before the 2026-11-27 rules. Its handover is in git history; nothing in it carries over (rebuild `HANDOVER.md`).

### 2026-11-28 · Rebuild thread "Rebuild BoschDdu dash" opens
Branch `claude/project-thread-ovnqwk`, draft PR #8 (opened 03:36 UTC). Target: the Bosch Motorsport DDU 10 as fitted to the BMW M4 GT3.

### 2026-11-28 · Research
`RESEARCH.md` written about 00:10 to 03:10 UTC: 16 features with sources, the match table, changes A to L, the gaps (`HANDOVER.md` closing line 30).

### 2026-11-28 · First build, before any board
Commit `2555e090` (step 1: the DDU 10 screen, LEDs and procedural housing), 03:10 to 03:35 UTC. The code came before the Penpot boards because the Penpot tab was queued behind two other dashes (closing line 30, a no that could not be fixed afterwards).

### 2026-11-28 · Direction check round 1
03:40 to 05:57 UTC, procedural housing, lavapipe renders. Cold reviewer seed 4417: gear 8 of 8, speed 8 of 8; "Don't know" on maker (V13 no). Nine findings; ghost 8s removed, outer pairs held steady in the strobe, red zone added. Five-viewpoint fan-out and `design:design-critique`; decision go with changes. Commits `b5dfb34d` (step 2), `c6d6d852` (step 3), `9a75acc5` (step 4, the housing recipe), `0ee0b268` (step 5, the review's findings and a black screen), `1adf2e15` (README).

### 2026-11-28 · ComfyUI bead-blast and Penpot board v1
Bead-blast macro about 04:15 UTC (`comfyui:bosch_ddu::BEAD_BLAST`, seed 71207). Penpot boards `BoschDdu_01..04` drawn about 05:18 UTC from the code's `Geom`.

### 2026-11-28 · Blender housing and direction check round 2
Housing build 2 rendered 06:45 UTC (`9a5e0515`); figures in Saira Semi Condensed 600 (`346e28d8`); logo zone empty while the logo loads (`63132735`). Round 2 06:39 to 06:45 UTC; decision go.

### 2026-11-28 · TJX: Penpot first
"never ever dont we always make in penpot first then code ?" (TJX, 07:08 UTC, quoted in `HANDOVER.md` closing line 30). Followed from then on.

### 2026-11-28 · Closing review and fixes
Frozen expectations of the closing round written 07:08 UTC. Cold reviewer seed 8361 (14 findings), `design:design-critique` (C1 to C7), `design:accessibility-review` (A1 to A6), `rust-review` (R1 to R10). Commits `f17087c7` (band holds the limiter peak), `41dce3f` (closing review fixes), `aab557d6` (housing build 3, darker smoked lenses), `d320f919` (board v2: boost's unit beside its value, drawn in Penpot first; goldens). Open after it: the horizon band's hard ends, the grain not visible at full frame, V5, V12 (base-hue badge) and V13.

### 2026-11-28 · Handover and goldens
`2c1e8c23` (handover, V1 to V26, verification, live bench and shots), `06923e34` (goldens made on the card under the rule of the day; workspace gate). Live bench share 0.015 ms p50; GPU 0.219 to 0.282 ms. Cloud spend for the thread well under $1 (lane total $2.90 of $50 after build 3).

### 2026-11-28 · Merged
PR #8 merged 08:42 UTC (rule 16). No six-lead review panel: the dash merged before the panel became mandatory and is listed in `BEFORE_THE_PANEL` (`tests/review_panel_gate.rs`).

### 2026-11-28 · Race page thread opens
Thread "Add real lap and tyre data to Bosch dash", branch `claude/project-thread-dz8c6d`, draft PR #47 (opened 12:41 UTC), worktree `%USERPROFILE%\Documents\Dash_Tools\wt\bosch_race`. Commits `f4281242` (the real DDU race page from the game's race fields) and `87aed37e` (review fixes: BEST dashes, cold tyre colour, RWD review car). Code and telemetry only; no Penpot, ComfyUI or Blender work.

### 2026-11-29 · Logo zone and branch merge
On `main`, `cdfe6e3d`: the OSD's custom name shows in every dash (LogoZone Brand / Name / Both). On PR #47, `d0fc28f0` merges `origin/main`.

### 2026-11-30 · Race page WIP
On PR #47: `b670bec6` (WIP lap tracker, race layout, handover shots and race goldens) and `447cd0a9` (merge of `origin/main`). PR #47 is still an open draft on 2026-12-01.

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md`, section BoschDdu: a thin grey housing outline with no depth, flat LED lozenges, a flat trapezoid gradient, empty blue bars, name and logo on the housing's lower edge; GPU p50 0.272 ms. TJX: "Seriously make sure all threads are correct alot of work looks like shit" (the audit's header).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\bosch_ddu\`: the main checkout's `mockups\BoschDdu` and `mockups\bosch_ddu-handoff`, and from the worktree `%USERPROFILE%\Documents\fh6-worktrees\bosch_ddu`; `research\` holds the research note, handover, README, spec, references and the branch copies (`branch-bosch_ddu`, `branch-bosch_race`); `masters\` holds the runtime files of both branches; `renders\` holds the renders, the main goldens and the handover shots; `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\bosch_ddu\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\bosch_ddu\research\references\`, and everything else to `D:\FH6\dashes\bosch_ddu\masters\google-drive\`. On Drive the folder held: `comfyui`, `goldens_card`, `hero_bosch_ddu_housing`, `housing_beauty_0_preview.png`, `housing_beauty_1_preview.png`, `housing_beauty_2_preview.png`, `textures_bosch_ddu_bead_blast_neutral_a443e36f330a_preview.png`, `textures_bosch_ddu_bead_blast_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\bosch_ddu\renders\BoschDdu\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF BoschDdu: no`, 40 confirmed findings: [issue #101](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/101). Main confirmed reasons: the housing's static rim measures p95 0.499 against the 0.20 cap while its body, side wall and unlit lenses do not read as hardware; the rev band stays in limiter ink at 74 to 75% rpm after an upshift; the shift lamp is near white where the research table says "matched"; labels and the boxed shift value measure 1.5:1 at a glance; and all four seats answered no to TV6.
- Latency of that review set: GPU 0.272 ms p50, 0.275 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\bosch_ddu\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The top LEDs: stages from `sig.shift_rpm` (none under `no_shift_cue`), the shift lamp steady from the shift point, the strobe only on `sig.on_limiter` (its clock starts at the limiter); the rpm digits' bounce hold keys on the limiter state and `limiter_rpm`; the limiter tick on the thousand grid sits at or past `limiter_rpm`, not `max_rpm`; the hero gear pulses on the limiter itself. Form unchanged. Goldens rewritten on lavapipe: `BoschDdu_race_03_redline_strobe` (the LEDs' strobe phase: the clock now starts at the limiter, not the shift point). Crop pair: `D:\FH6\dashes\bosch_ddu\review\revs-adopt\`. Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The brow's middle six LEDs take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The brow's middle six LEDs: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). New test: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear). No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-strip` (PR 231), part 2 of the limiter light (Lead · Design, 2026-12-22 14:24 UTC: "PASS for BoschDdu, ValkyrieLmp1, VisionSpatialGlass, LiquidGlass and TeslaAdas, with five terms for the code."). Until now the middle six lights flashed on the limiter, over 218 px, in the colour of the shift.
- Shift: as before, all ten steady in the shift lamp.
- Limiter: eight lights turn the alarm red and hold. The fifth and sixth, over the gear, go dark, and in each a white core of at most 42 px flashes. It follows the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- The gear no longer pulses on the limiter, in any style.
- In the top gear no light says shift, because there is no gear to shift to; the limiter shows as in the other gears.
- After the change panel (22 December 2026): the held red is 0.60 of the alarm red instead of 0.45, and in the top gear the lights go dark on the frame the look ends, where stage lights came on again for two frames.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\strip\BoschDdu\`, Penpot page "08 · Limiter look".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). Regular Saira for every figure, 600 for the gear and 500 for the rest; Share Tech Mono, a little heavier, for the labels, drawn 1.28 times as wide (`TextStyle::stretch`): on the DDU 11's press photo a letter steps on by its whole height. Inside the panels a word takes what its value leaves it, at most 1.24 (`row_stretch`); for that room the boost is written in whole psi from ten, 6 px from its unit. Gear 10 is set at 0.77 so that it fits the beam, and the speed's cap is 56 (was 58) so that three wide digits fit the narrowest panel. Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.
### 2026-12-23 · The logo prints at the labels' light
With TJX's own logo (PR 281, the menu's chat). A logo picture stood at 0.084 of light beside labels at 0.19, because `LOGO_SHARE` came off a label ink that is at 0.47 opacity already. A car's logo now stands at 0.18 and TJX's pearl at 0.41, 0.48 at its brightest (4.5:1 at the glance, before 2.7:1). The names were right and did not change, and neither did a golden: the goldens draw names. `crates/fh6-clusters/tests/component_logo.rs` reads the light back from the drawing. Lead · Design's yes: 23 December 2026, 00:54 UTC.

### 2026-12-27 · Board v3 sources and signal study

- Registered Bosch Motorsport’s `ddu10_press.jpg` (5542 × 3117, SHA-256 prefix `53f538f0`) with the four corners in [SKILLS.md](SKILLS.md). At 624 × 374 the outer hairline fits (312.63,189.86), R141.93, within 1% of the 34.5 mm check. The bright line is R129.96. A darker transition sits near R136. Mark both on the R135 guide. Horizon y223.25, beam edges about 45 px apart at the horizon and 237 at the foot, with light near 0.01 at y370.
- The ten top slots follow the brow from y−53 at the ends to −64 in the middle. The five down each side start at y3, pitch 36. The dark top pair is about 21 × 5.75. The lit centres measure 0.709 green and 0.901 yellow. At the same light spread and the current red, a centre sample through the glance filter projects to 2.37 to 2.52 against black. Check red against ground and white against red together on the actual board. Secondary `ddu11_press.png` (2000 × 1125, `e2eb4e65`) shares the circular scale, horizon near 60% of screen height and beam. Its straight eight-light row and housing belong only to the DDU 11.
- The proposed tangent outline came within 3.86 px of all 2,734 samples along the metal-to-joint boundary. The lower right reached 4.11 px when shifting the photo sample by one source pixel and lowering the edge threshold. The ground glass highlight is another 4 to 5 px inside. Keep the separate glass overlay and the bevel ruling. No board has passed this check.
- On signed `7b2a3ed1`, `board_v3.rs` uses the kit and the real review sequence. At 8,439 shift, slots nine and ten already rise at 8,205 and 8,439 rpm in the active code. The study also corrects the one-rpm early steps at three and eight. Frame 42 is still at cut in fourth. The band returns to primary on 43 and the slots fall to 6, 1, 1 through 45. At 8,700 cut the tick is at 396° on a 9,000 scale, red over 7.83°. Independent source review covered these transitions and the held core clock. Check the pinned library run separately. No active release or drawing changed.
