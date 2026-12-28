# LiquidGlass: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Pattern-setter of the Liquid Glass family
The Phase 3 catalog names `LiquidGlass` the first pattern-setter ("Defaults first, then one pattern-setter per family"). Evidence: `docs/PROGRESS.md` decision log, 2026-11-21.

### 2026-11-22 · Scaffold
Phase 7 setup scaffolds every catalog dash. Evidence: commit `33dcc78a`.

### 2026-11-23 · First pilot (Phase 7 setup, chat 07-00)
The setup chat builds the first LiquidGlass pilot with the shared `common/` helpers on branch `claude/exciting-napier-8fa678`: one 1240 × 360 dark capsule with a painted rim and a pendant drop. Evidence: commits `81cd11fd`, `be26a4fa`, `36a266a1`; `docs/PROGRESS.md` phase table.

### 2026-11-27 · First pilot rejected; optics spec
TJX rejects the first pilot ("a dark slab with blobs", CATALOG.md brief). The kit gains physically based glass and `docs/specs/optics.md`. Evidence: commit `6f1d9dd9`; [RESEARCH.md](RESEARCH.md) §4.

### 2026-11-27 · Rebuild thread (thread 1 of the v2 rebuild plan), committed on `main`
- 13:11Z `RESEARCH.md` written (committed 13:42Z); 13:50Z to 13:58Z Penpot boards; 14:09Z ComfyUI studio panorama; by 14:18Z Blender studio.
- First build on optical glass (commit `d6c1b94f`); first render and direction check posted 14:58Z.
- 15:18Z TJX: "exactly we want 2027 future not anything less just modern in all fairness". Decision: go with changes.
- Second build (commit `7be8b37e`): every piece a dome and a lens, gear magnified about 1.15 times, upshift ripple, braking fuse. Second render posted 15:37Z.
- 16:00Z TJX: "yeah i mean as soon as you can and working with other chata go through it, you should have installed skills to be revieweing this yourself more so i can be hands off". 16:01Z TJX: "good there is no rush, when fable runs out switch to opus max and ultracode if you wanna smash it out". From here the self-review stands in for TJX's check.
- 16:07Z to 16:24Z hands-off review (`design:design-critique`, `design:accessibility-review`, `rust-review`); third build (commit `0f53915`); boards redrawn 15:58Z to 16:07Z.
- 18:27Z TJX, through the coordinator: "i want fucking god tier on hoiw muh ive sprnt".
- 18:32Z to 18:38Z Blender studio rebuilt at 4096 px faces on the cloud lane: 364 s, $0.09, the thread's whole cloud spend.
- Visual review on frozen expectations (17:35Z), renders 18:44Z, 19:17Z, 19:40Z and 20:41Z; cold reviewer once; critic pass and pre-commit check fixed coverage dimming, the strobe's clock, the bead jitter on the limiter and the bead covering the ribbon.
- Closing review: lines 21, 30 and 34 no about past work; line 39 no (V5, V6, V12, V13, V15, V20). Close commit `a40b0192`; merged with the host CPU phase at `af87bf4`; GPU 0.333 to 0.489 ms per state after the merge. Handover after the merge: commit `21e8a061`. Evidence: [HANDOVER.md](HANDOVER.md).
- No six-lead review panel: the rule came on 2026-11-28; the dash is listed in `BEFORE_THE_PANEL` of `crates/fh6-clusters/tests/review_panel_gate.rs`.

### 2026-11-27 · v1 removed
Rust fix phase E removes the v1 clusters. Evidence: commit `e6295752`.

### 2026-11-28 · OSD studio glass
The OSD shares one studio glass with LiquidGlass. Evidence: commit `d88383ca`.

### 2026-11-29 · Listed as a loved direction
`tjx-verdicts.md` lists the pilot direction under "Loved" with TJX's 2026-11-27 words. Evidence: `.claude/skills/fh6-visual-review/references/tjx-verdicts.md`.

### 2026-12-01 · Quality audit
The "Quality audit" session finds: the best of the glass set; the unlit shift lights are small dark dashes; the rpm figure and the logo float under the lenses with no drop of their own; GPU p50 0.394 ms, p99 0.461 ms (close to the limit). Evidence: `D:\FH6\audit\2026-12-01\findings.md`.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\liquid_glass\`: `research\` (HANDOVER.md, README.md, RESEARCH.md, spec.md); `renders\` (the main checkout's `mockups\LiquidGlass` and `mockups\LiquidGlass_t` work, goldens from `main`, handover shots); `review\`. `boards\` and `masters\` are empty: no board export was found locally, and the Google Drive folder was not mounted.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\liquid_glass\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\liquid_glass\research\references\`, and everything else to `D:\FH6\dashes\liquid_glass\masters\google-drive\`. On Drive the folder held: `liquid_light_master.png`, `penpot-cockpit-01-idle_preview.png`, `penpot-cockpit-02-mid-cruise_preview.png`, `penpot-cockpit-03-redline-strobe_preview.png`, `penpot-cockpit-04-drift-braking_preview.png`, `penpot-hood-01-idle_preview.png`, `penpot-hood-02-mid-cruise_preview.png`, `penpot-hood-03-redline-strobe_preview.png`, `penpot-hood-04-drift-braking_preview.png`, `render-cockpit-02-mid-cruise-before_preview.png`, `render-cockpit-02-mid-cruise-closeup_preview.png`, `render-cockpit-02-mid-cruise_preview.png`, `render-cockpit-03-redline-closeup_preview.png`, `render-cockpit-04-drift-braking-closeup_preview.png`, `render-cockpit-upshift-ripple-closeup_preview.png`, `render3-cockpit-02-mid-cruise-closeup_preview.png`, `render3-cockpit-02-mid-cruise_preview.png`, `render3-cockpit-03-redline-closeup_preview.png`, `render3-hood-02-mid-cruise-closeup_preview.png`, `studio_env_master.png`, `studio_nx.exr`, `studio_ny.exr`, `studio_nz.exr`, `studio_plate_master.png`, `studio_px.exr`, `studio_py.exr`, `studio_pz.exr`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\liquid_glass\renders\LiquidGlass\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF LiquidGlass: no`, 45 confirmed findings: [issue #97](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/97). The checker confirmed 45 findings (11 of them in part) and the seats answered 28 lines no: the labels and units fail the blur gate (2.1 to 2.3:1 against 4.5:1), the shift-now cue is dimmer than the stage before it, the shift point has no hysteresis, the limiter bloom spills outside the envelope plus 40 px, the gear lens's key glint is brighter than the numeral, and three of the four seats answered TV6 no.
- Latency of that review set: GPU 0.394 ms p50, 0.461 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\liquid_glass\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The cabochon strip: whole in the shift colour, steady, from `sig.shift_rpm` (120 rpm release), the strobe only on `sig.on_limiter` (its clock starts at the limiter), no shift light under `no_shift_cue`; the rod's scale, its spring and its graduations run to `limiter_rpm`; the bead's heat and the gear's pulse key on the limiter itself. Test `the_strobe_starts_on_at_the_shift_point` became `the_shift_is_steady_and_the_strobe_starts_on_at_the_limiter`. Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are at noise level). Owed (spec 6.x form items, not done): the one-rod form. Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The 16 cabochons take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The pills and the shared cue: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). The cue climbs once and stays, where it fell back with every bounce. The bead and the ribbon stay at the peak of the bounce (`Signals::light_rpm`); the rpm figure shows the revs as they are. Everything that holds ends on one frame when the revs fall more than 10% under the limiter (Lead · Design, 12:23 UTC). New tests: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear) and `assert_rev_light_stays_through_a_bounce`. No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-strip` (PR 231), part 2 of the limiter light (Lead · Design, 2026-12-22 14:24 UTC: "PASS for BoschDdu, ValkyrieLmp1, VisionSpatialGlass, LiquidGlass and TeslaAdas, with five terms for the code."). Until now all 16 cabochons flashed on the limiter, in the colour of the shift.
- Shift: the cabochons take the paler shift lamp (`Palette::shift_lamp`). The plain colour was darker than the build-up before it (RL11).
- Limiter: 14 cabochons turn the alarm red and hold. The two over the gear go dark, and in each a white core of at most 42 px flashes. It follows the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- As before, the 16 fuse into one bar of glass on the limiter, and the bead turns white with a red halo.
- While the cabochons stand apart each is a draw of its own. As one shape every pixel of the strip paid for all 16, and the dash went over 0.5 ms on the card.
- The gear no longer pulses on the limiter, in any style.
- In the top gear no light says shift, because there is no gear to shift to; the limiter shows as in the other gears.
- After the change panel (22 December 2026): the two white cores stand on the figures' black while the limiter holds, so that they show over a bright bonnet in the hood view too. In the top gear the cabochons go dark on the frame the look ends, where stage lights came on again for two frames.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\strip\LiquidGlass\`, Penpot page "08 · Limiter look".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). The gear is Manrope 700, speed, rpm and the side figures Manrope 600, the words Inter 600 in mixed case (500 read only 2.3 to 2.5:1 at the glance) (Power, Boost, mph, rpm), instead of Saira Condensed, Titillium Web and wide-set capitals. The speed stands with its unit in the middle of its lens. The boost's decimal point has half a digit of room and the figures' own white, so 16.0 no longer reads as 160. Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.
### 2026-12-23 · TJX's own logo is held to 0.40 of its light
With TJX's own logo (PR 281, the menu's chat). At the usual light it read stronger at the glance over the game's cockpit than BOOST, the small live figure beside it (5.6 against 4.4:1). `common::label::QUIET_LOGO_LIGHT` holds it to 0.40. A car's logo did not change. The rule is Lead · Design's of 23 December 2026, 00:54 UTC.

### 2026-12-27 · One-rod geometry for #97

On `codex/qualify-liquid-glass-7b2a3ed1` from `7b2a3ed1`, `cargo test -p fh6-clusters --locked --offline --lib liquid_glass -- --nocapture` passed all 15 tests in the cloud. Three new checks run only in tests. An 8 px emitter in a 34 px sapphire rod gives about 23 px of light. In each view, 54,104 integer rpm readings put the front edges on the scale and keep the beads apart until shift. With the shared blend, the gap is already closed at one rpm below shift. With two separate necks at full braking, the gear rim stays within 2 px of round from 20 degrees away from each joint.

The neck check uses straight-sided drops. The private R3 study keeps the shift steady. The bowed drops, glints, held shift and limiter still need pictures. No live geometry, assets or goldens changed. The one-rod board still needs R0 and the change panel remains open under #290.

### 2026-12-28 · Held limiter study for #97

On `codex/qualify-liquid-glass-383fa6c9` from `383fa6c9`, the [private optical checks](SKILLS.md#private-one-rod-studies) found 32 red flash pixels in each R3 strobe crop. Isolating the white light removed them but weakened the hood pulse. Candidate F kept all 11 rows of the original red contact and increased the hood pulse from 104 to 132 changing pixels. The maximum change in relative luminance at the glance was 0.478 for R3, 0.232 after isolation and 0.292 for F. With white disabled, F’s steady sign measured 3.058:1 in blue and 3.086:1 in Porsche.

Across 10,056 archived rows, the signal and clock check against the signed source reproduced the study’s light levels within 0.000001. On the held crops, the isolated cockpit and F hood showed a 10 Hz strobe with no red flashes. Neither Breath nor Steady flashed above 3 Hz. These CPU studies leave the full transition, live timing, R0 and #290 open. No runtime, assets or goldens changed.
