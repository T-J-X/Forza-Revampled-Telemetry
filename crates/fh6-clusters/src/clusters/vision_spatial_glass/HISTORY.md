# VisionSpatialGlass: history

This log is append-only, dated and oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry. Dates are the commit dates `git log` prints and the times the handover records (UTC).

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
Commit `33dcc78a` (catalog, 48 scaffolds, registry, review harness). The scaffold's golden from the re-cut (`4912480`) is the handover's "before" frame.

### 2026-11-28 · Code re-cut
Commit `2d1f114a`: build #10, catalog row 2, Apple Vision (its lead), `concept`, Liquid Glass, cockpit.

### 2026-11-28 · Thread "Build VisionSpatialGlass dash" starts; research and recipe
Branch `claude/project-thread-cx5bbu`, PR #20. Research note `f7292ba3` (step 1: the benchmark is a visionOS window with its ornaments). Asset recipe `7c6f2278` (ComfyUI cabin panorama, Blender cabin studio).

### 2026-11-28 · Penpot boards, first build, "This is ass"
TJX rejected the first flat outline sheet: "This is ass" (RESEARCH §9; tjx-verdicts.md). Board v2 on Penpot page `07 · VisionSpatialGlass` replaced the brief's ribbon with the back-to-front rev tunnel and added the dim sky, from TJX's words on the AmgMbuxSuperscreen board. First build `88d171d3` (rev tunnel, sky, glass wings, pane, puck, blade); `46b820ba`, `e7947972` (floor glow, matrix row); handover draft with frozen expectations `3950d0b6`; cabin environment from the cloud lane `e61bb5d`. TJX at 08:53 UTC on the first-build sheet: "This is on path to being insane holy! Love this how it's going" (HANDOVER; tjx-verdicts.md "Loved").

### 2026-11-28 · Direction check
Frozen expectations at 08:58 UTC; cold reviewer seed 1101 at 09:12 (gear first, speed second, the tunnel third; source "don't know"; the wings "give no reading"). Fixes `f38e0ff` (tunnel head ring, numerals light as rpm passes, rpm scale on both wings, unit by the speed, wings clear of the pane), `229995e5`, `70c20a37`. Decision **go with changes**, TJX's words winning over V13 and V15 no (`f0f5131e`).

### 2026-11-28 · Board v4 and research section 10
`7cde7c42`: board v4 pane, warp on upshift, tunnel tubes, sky and streaks. Research `2e9e18fa`, `8333d43e`, `75dc2a8d`, `fa8eee6a`, `7bba79e7` (behaviour, motion, telemetry, edge cases, ring spacing against true perspective, the plan for the 4K library, the newly decoded fields). `7ff7052d` (thin wing numerals on high-revving cars; streaks backwards in R, still while paused), `bcbd37e8` (glass thickness by size).

### 2026-11-29 · Board v5 "spatial portal"
TJX on the v4 render: "back to the drawing board (penpt i say) not bad but could be so much better"; on the logo zone: "car brands do have to change when you change car or the user can add there name in the OSD" (RESEARCH §11). The v4 render measured 0.51 to 0.56 ms GPU (over budget). Board v5 (`v5 · 01` to `v5 · 05`): rings from scale 0.42 so every ring frames the pane, unlit rings as corner nodes, an rpm ribbon under each wing's glass, thinner wings. Code `f62f2356`; `dc017124` (bead and halo inside the rim, drawn halos dropped for the GPU budget: limiter 0.44 ms).

### 2026-11-29 · Closing review
Frozen expectations at 07:35 UTC, board v5 tolerance changes logged at 20:30 UTC. Cold reviewer seed 2911 at 20:55 UTC: gear, speed, tunnel, then the pills; "don't know" for the source; "the left scale runs 8 to 1, and two scales show one value"; a seam through the gear (fixed). Fixes `334fadbd` (sky as light, clouds inside the envelope, black cores under the blade and ribbons), `719825ce` (gear clipped inside the pane), `842b5102` (review fixes), `27cd0718`, `9468118a`, `7e272d40` (resume after a hidden gap), `78c80b4a` (closing checklist, handover shots, v5 board ids). GPU sequence p99 0.439 ms.

### 2026-11-30 · Six-lead review panel and fixes
On head `78c80b4` (code as at `7e272d4`): `hmi-design-director` (3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker`; some seats stopped on the usage limit and resumed with the same brief. The checker confirmed every finding but one (the KPR8 notch). TJX on the tunnel shared with AmgMbuxSuperscreen: "Keep both tunnels". Fixes `093b0054` (limiter head ring and hot cores under the pods, near-black unlit pods, ribbon leaning white on the limiter with a warning halo on the bead, no floor glow on the limiter, warp clear of the gear, streaks in the tunnel's bloom layer and still in calm, dimming by intensity, resume and sheared-envelope tests, RESEARCH corrections). Reported, not fixed: speed placement and the idle "0", the puck over the pane, label contrast, painted glints, no liquid fusion, the `ShiftLights` release lag, the base-hue badges, the cabin plate and its cache key, the bevel stipple, the parked GPU time. Handover `88459144`.

### 2026-11-30 · Live bench and goldens
Live bench at `093b005` (09:38 UTC): CPU per frame p50 0.673 ms against the scaffold's 0.633, own share 0.040 ms. Main's goldens regenerated on WSL lavapipe in `b9e65d5f` (TJX: "WSL lavapipe here"). This dash's goldens written on WSL lavapipe at 09:43 UTC, checked twice, rewritten byte-identical (`f7057473`). TJX's goldens words, relayed by the coordinator: "Cloud lavapipe only" (29 Nov), "WSL lavapipe here", "Yes, restart it", "Merge PR #76 now". Cloud spend for this dash: not recorded (closing line 34 no).

### 2026-11-30 · Merged
Rule 16 gate on `f705747` (check, `cargo test --workspace`, clippy, fmt green); `28a8a7d3` records it. `REVIEW PANEL VisionSpatialGlass` posted; `MERGED VisionSpatialGlass · 28a8a7d` (PR #20 merged at 09:58 UTC; GitHub deleted the branch). Coordinator commits `1a83d972` (catalog ✅, matrix count) and `977d4787` (ledgers).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` (on the thread's 4K crop of 2026-11-30; main's render was pending): two rpm sliders show one value and the left runs 8 to 1; the logo sits inside the right slider's capsule under its scale; the shift-light bar is a dark strip whose unlit cells barely show; the thin ray lines with dots at the four corners carry no data. The design sign-off board plans a rework of every built dash on a `claude/rework-*` branch; this dash is merged, not accepted.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive" (TJX, 2026-12-01: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Copied to `D:\FH6\dashes\vision_spatial_glass\`: the worktree `%USERPROFILE%\Documents\fh6-worktrees\vision_spatial_glass` and `E:\fh6-scratch\vision_spatial_glass` (before scaffold, bench, gate, goldens and panel notes, mockups, pre-v5 mockups, render profile), into `research\`, `masters\`, `renders\` and `review\`; `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\vision_spatial_glass\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\vision_spatial_glass\research\references\`, and everything else to `D:\FH6\dashes\vision_spatial_glass\masters\google-drive\`. On Drive the folder held: `cabin_env_master.png`, `cabin_nx.exr`, `cabin_ny.exr`, `cabin_nz.exr`, `cabin_plate_master.png`, `cabin_px.exr`, `cabin_py.exr`, `cabin_pz.exr`, `penpot_glyphs.json`, `penpot_v2`, `penpot_v3`, `penpot_v4`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\vision_spatial_glass\renders\VisionSpatialGlass\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF VisionSpatialGlass: no`, 33 confirmed findings: [issue #98](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/98). The puck's glass sits on the pane's glass with a 34 px overlap and a visible seam, the pane's body is never off over black, tunnel rings run through the wing numerals, the "RPM ×1000" label and the logo, the speed unit, that label and the logo read 1.9 to 2.7:1 against the 4.5:1 blur gate, and on the limiter the tunnel takes the pods' hue while the pods (0.291) are dimmer than the green (0.504) and amber (0.459) stages before them.
- Latency of that review set: GPU 0.418 ms p50, 0.437 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\vision_spatial_glass\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The blade strip: steady in the dash's own shift colour from `sig.shift_rpm` (120 rpm release), the strobe only on `sig.on_limiter` (its clock starts at the limiter), no shift light under `no_shift_cue`. The rev scale, its span and the numerals run to `limiter_rpm` (`EngineMaxRpm` when none is known); the limiter cue and the hero gear's pulse key on the limiter itself. Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are at noise level). Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The blade's 15 pods take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The blade's pods and the violet glow: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). The glow climbs once and stays, where it fell back with every bounce. The tunnel, its light round the gear and the lit numerals stay at the peak of the bounce (`Signals::light_rpm`, the new `RevLight`); the wings' ribbons and their two balls show the revs as they are. Everything that holds ends on one frame when the revs fall more than 10% under the limiter (Lead · Design, 12:23 UTC). New tests: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear), `assert_rev_light_stays_through_a_bounce` and `the_balls_on_the_wings_follow_the_revs_through_a_bounce`. No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-strip` (PR 231), part 2 of the limiter light (Lead · Design, 2026-12-22 14:24 UTC: "PASS for BoschDdu, ValkyrieLmp1, VisionSpatialGlass, LiquidGlass and TeslaAdas, with five terms for the code."). Until now all 15 pods flashed on the limiter, in the colour of the shift.
- Shift: the pods take the paler shift lamp (`Palette::shift_lamp`). The plain colour was darker than the build-up before it (RL11).
- Limiter: 14 pods turn the alarm red and hold. The pod over the gear goes dark, and in it a white core of at most 42 px flashes. It follows the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- The tunnel's lines, the light round the gear and the rev bars turn the same red on the same frame and hold. Before, they faded to violet in a quarter of a second. The wings' edges are lit on the limiter alone: they come up in that red within a quarter of a second.
- On the limiter the two rev bars are a third thicker and each is one piece: as thin as before they read 2.8:1 at a glance, and the seam at the shift point showed as a notch.
- The gear no longer pulses on the limiter, in any style.
- In the top gear no light says shift, because there is no gear to shift to; the limiter shows as in the other gears.
- After the change panel (22 December 2026): the held red is 0.60 of the alarm red instead of 0.45. In the top gear the tunnel, the rev bars and their numerals keep the rev colours up to the limiter, and the pods go dark on the frame the look ends, where stage lights came on again for two frames.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\strip\VisionSpatialGlass\`, Penpot page "08 · Limiter look".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). One family, Outfit: the gear at 600 with cap 200, the speed at 500 with cap 92, the scale at 500 and the words at 600, in lower case (mph, rpm ×1000). The scale of a car that revs past 10,000 shows both digits (it said 2 for 12). Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.

### 2026-12-26 · EV scale and limiter checks for #98 F30

On `codex/qualify-vision-spatial-glass-7b2a3ed1` from `7b2a3ed17bd0dea6d0adc4d1c1d36061eab7819e`, only the tests in `mod.rs` changed. The wing spacing test now includes `SimCar::EV_SINGLE`. With zero idle and a 16,000 rpm limit the visible labels are 5, 10 and 15. A second test feeds simulated first-gear packets through `SignalSmoother` and the strip. At 15,000 rpm the motor has crossed the driver's 90% shift point and the lamps stay dark. At 16,000 the limiter lights. Lifting to 8,000 clears it.

`cargo test -p fh6-clusters --locked --offline --lib vision_spatial_glass -- --nocapture` passed all 17 matching tests on Linux. The tested `mod.rs` SHA256 begins `a513e5ac08fe`. No game telemetry, artwork, runtime code or goldens changed. The car-aware revs R0 remains in scope for its change panel. The visual gate in #290 remains open.

### 2026-12-27 · A 4,500 rpm shift and an exact EV setting for #98

On the same branch and base, `mod.rs` (SHA-256 `c0a6d7237b0e` prefix) now checks a 90% setting against a 5,000 rpm cut even though the packet maximum is 5,600. The shared driver lights the shift at 4,500, holds through 4,380, releases at 4,379 and enters the limiter at 4,925. The EV case also checks 14,400 rpm against its 16,000 rpm limit with no shift cue.

`cargo test -p fh6-clusters --locked --offline --lib vision_spatial_glass -- --nocapture` passed all 18 matching tests on Linux. Only test code changed. These are synthetic signals through the existing blade, before board v6. The board, EV picture and visual findings in #290 still need review.
