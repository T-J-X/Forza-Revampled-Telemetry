# ValkyrieLmp1: history

This log is append-only, dated and oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry. Dates are the commit dates `git log` prints and the times the handover records (UTC).

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
Commit `33dcc78a` (catalog, 48 scaffolds, registry, review harness). CATALOG later noted that this dash was shown as in progress by the older table and had no thread.

### 2026-11-28 · Code re-cut
Commit `2d1f114a`: build #9, catalog row 13, Hypercar, `recreation`, Race Dash, cockpit and hood.

### 2026-11-28 · Thread "Build ValkyrieLmp1 dash" starts; step 1 research
Branch `claude/project-thread-rck9qi`, draft PR #19; introduction `DASH ValkyrieLmp1`. Research `bdf98171` (the Valkyrie's wheel OLED, a round rev counter to 12, ten blue shift lights). Recipe and a forged-carbon material in the hero library `923eae10`. Handover draft with frozen expectations `661030ea` (F1 to F11, written before the first render).

### 2026-11-28 · Boards v1 and v2, first build, direction check
`31694e36`: the dash from the v1 Penpot board. `7fa56c5c`: board v2 (rev tunnel, friction circle, wider window, speed cap 104), replacing what the game does not send. Direction check on the procedural face (renders on lavapipe, cold reviewer seed 913): "don't know" for the source, every gear and speed right in the blind read, the face flat grey. Decision **go with changes** (the Blender face). Fixes `21b37037` (a caution band, gear cap 168 and gear bloom cut, steady power readout). README with board ids `6c09d17c`.

### 2026-11-28 · Research passes 2 to 4, housing switch, pre-build kit
Research `33b6af41` (pass 2, texture plan), `8476f90f` (pass 3: real behaviour, motion, telemetry, edge cases), `d511a558` (the cause of the dim labels with the housing off), `ac65d72a` (pass 4: the full FH6 packet). Housing switch `f4168d55`, then the shared Housing row `a4a6f1f9`; `8ab8855e` (encoder labels through `bezel::level_alpha`). Pre-build batches `f8f65dde`, `e59abb14`, `ecc75e5e`, `7551d84f`; recipe on the library's computed forged carbon `b6603c59` (seed 90002). Merge of `origin/main` `11c7d870`. Cloud spend that day $0.069.

### 2026-11-29 · Resume, the face rebuilt, board v3 and v3.1
Resumed from a detached worktree: the 28 Nov cloud plates had never been committed; they were carried onto the branch, found flat grey (F1 failed) and rebuilt. TJX on resume: "remember we also have a version of this without the slab"; on disk space: "use disk e for all for now" (HANDOVER). Research pass 5 with the two reference photos (R1 the real car's press interior, R2 the replica's dashboard); `1a1b2224` (forged carbon restyled by ComfyUI over the computed chips, gold encoders from the real wheel, friction circle at 2.5 g, board v3). `ed1bf6a6`: the chin (board v3.1) with the car's logo and the custom name. `e9848138` (no halo or bloom on the screen), `1acaa279` (printed scale at the 0.2 cap, no bloom on the pods), `eb3b36d7` (cold-review fixes: trace caption, restyle at denoise 0.35 tiled at 2200 px, smoked LED caps), `3fdffc80` (the chin follows LogoZone). Cloud spend that day $0.510; the thread's total $0.579. TJX on goldens: "Cloud lavapipe only".

### 2026-11-29 · Closing review
Closing renders on the PC's RTX 3070 Ti into `E:\fh6-scratch\valkyrie\final\` (Brand, Name, Both, face off). Cold reviewer seed 2911: gear first, speed second, the gold knobs third, source "don't know"; the face "reads as crushed foil or a plastic bag" (fixed). V13 and V15 no (not recognised; masses differ from R1 by the deliberate change of shape), V17 and V18 no (knurl, spun caps). Handover draft `3618ff4` (exit criteria, V1 to V26, closing checklist). Paused 21:16 UTC for usage staggering.

### 2026-11-30 · Six-lead review panel and fixes
Resumed 01:00 UTC. Panel on head `3618ff4`: `hmi-design-director` (3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker`; four seats stopped on the usage limit and were resumed with the same brief. Findings in `E:\fh6-scratch\valkyrie\panel\findings.md`. Fixes `3d4ea10f` (limiter latch, arc and tunnel steady, encoder arcs at 55%, no resting brake line or trace box, smoked unlit lenses, gear snap, felt-force friction circle, hood name, font restore, numeral step, research pass 6) and `c4e0bb23` (rustfmt). Reported, not fixed: the asset round (knurl, spun caps, finer marble), a hood layout of its own, gear 10, the real car's red C-arc as an alternative not taken. Matrix row gains `race_on`. Coordinator: PR #76 on main (091386d), TJX "Merge PR #76 now".

### 2026-11-30 · Merged
Rule 16 gate on the merged head `aa517f6`, then again on `fbbd50a` after `main` moved: 1,341 passed, 0 failed, check, clippy and fmt clean (`5a323d16` records it). `READY FOR MERGE ValkyrieLmp1 · PR #19 · head fbbd50a`, then `main` fast-forwarded to `fbbd50a`; PR #19 merged. A follow-up push re-created the branch at `fbbd50a` (nothing `main` lacks). Coordinator commits `59dc9efa` (catalog ✅; stamped 2026-11-29 18:44 −08:00) and `6ff3127d` (ledgers). The thread wrote no goldens: under PR #76 the card renders without comparing.

### 2026-11-30 · Goldens regenerated on WSL lavapipe
`b9e65d5f` (TJX, 2026-11-30: "WSL lavapipe here"): every golden of `main` rewritten on lavapipe in WSL, this dash's eight (cockpit and hood) included.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`: the forged carbon reads as blurred grey camouflage; the gold knurled rings look pasted on; the eight top and two corner buttons are flat grey lozenges; the screen is a generic arc tach with TC and ABS as plain text and needs a side-by-side with the real wheel; the trace panel is small and its title longer than the trace; GPU p50 0.255, p99 0.260 ms. The design sign-off board plans a rework of every built dash on a `claude/rework-*` branch; this dash is merged, not accepted.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive" (TJX, 2026-12-01: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Copied to `D:\FH6\dashes\valkyrie_lmp1\`: the worktree `%USERPROFILE%\Documents\fh6-worktrees\valkyrie`, `E:\fh6-scratch\valkyrie` (logs, blind packets and key, final renders, panel and gate notes) and `E:\fh6-scratch\valkyrie$2`, into `research\`, `masters\`, `renders\` and `review\`; `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\valkyrie_lmp1\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\valkyrie_lmp1\research\references\`, and everything else to `D:\FH6\dashes\valkyrie_lmp1\masters\google-drive\`. On Drive the folder held: `board_v1`, `board_v2`, `board_v3`, `build1`, `comfyui`, `hero_prebuild_valkyrie_lmp1_encoder_ring_knurled_184`, `hero_prebuild_valkyrie_lmp1_knurled_anodised_disc`, `hero_valkyrie_cockpit`, `hero_valkyrie_hood`, `prebuild`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\valkyrie_lmp1\renders\ValkyrieLmp1\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF ValkyrieLmp1: no`, 49 confirmed findings: [issue #95](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/95). The checker's confirmed items make 49 findings, among them that the LED caps read as flat fills and part from their housings under G, that the hood view is the cockpit layout at 0.7 with labels under 17.7 px, that the knurl rings, the idle arc segment and the thousand ticks sit over the 0.2 static cap, that labels and the trace fall below the glance minimums, and that all four seats answered TV6 no.
- Latency of that review set: GPU 0.255 ms p50, 0.260 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\valkyrie_lmp1\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The shift pods use `ShiftLights::update_split` with the tokens' 120 rpm hysteresis: the steady shift lamp (`Palette::shift_lamp`) from `sig.shift_rpm`, the strobe only on `sig.on_limiter` (its own 0.985/0.975 latch is gone), nothing of the shift under `no_shift_cue`. The tunnel and the arc's hold key on `limiter_rpm`; the hero gear pulses on the limiter itself. Form unchanged. Goldens rewritten on lavapipe: `ValkyrieLmp1_03_redline_strobe`, `ValkyrieLmp1_hood_03_redline_strobe` (the pods' colour on the limiter is now the S5 shift lamp). Crop pairs: `D:\FH6\dashes\valkyrie_lmp1\review\revs-adopt\`. Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (the coordinator's order; Lead · Design's C1). The shift pods take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at the full shift-lamp level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The pods: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). The dial and the tunnel hold their limiter look (`Signals::limiter_held`); the arc's head shows the real revs at once. New test: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear). No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-strip` (PR 231), part 2 of the limiter light (Lead · Design, 2026-12-22 14:24 UTC: "PASS for BoschDdu, ValkyrieLmp1, VisionSpatialGlass, LiquidGlass and TeslaAdas, with five terms for the code."). Until now all ten lights flashed on the limiter, in the colour of the shift.
- Shift: as before, all ten steady in the shift lamp.
- Limiter: eight lights turn the alarm red and hold. The two over the gear go dark, and in each a white core of at most 42 px flashes. It follows the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- The gear no longer pulses on the limiter, in any style.
- In the top gear no light says shift, because there is no gear to shift to; the limiter shows as in the other gears.
- After the change panel (22 December 2026): the ten lamps keep the family's blue and violet on a car of any brand, because in a red brand's own colour the last lights before the shift were the limiter's picture; a colour the driver chose in the OSD stays. The held red is 0.70 of the alarm red instead of 0.45. In the top gear the lamps go dark on the frame the look ends, where stage lamps came on again for two frames.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\strip\ValkyrieLmp1\`, Penpot page "08 · Limiter look".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). Gear, speed and power in Barlow Condensed 700, leaning 8 degrees with the dial's numerals and the units: on the car's own screen (P3) a 0 is 0.45 as wide as it is high. The words are Barlow Semi Condensed 600 in mixed case; the print on the wheel keeps its capitals. The speed keeps its cap of 104, centred over its unit and clear of the dial with any three digits. Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.
### 2026-12-23 · The logo and the driver's name print at the labels' light
With TJX's own logo (PR 281, the menu's chat). The chin's logo and both names were dimmed twice: `LABEL_ALPHA` came off a label ink that is at 0.47 opacity already, so they stood at 0.085 beside labels at 0.18, and at less than half of that with the row Outside frame off. All of them now stand at 0.18, with the frame and without it; TJX's pearl at 0.40, 0.46 at its brightest, with the forged carbon behind it. The eight goldens changed only in the name under the window. `crates/fh6-clusters/tests/component_logo.rs` reads the light back from the drawing. Lead · Design's yes: 23 December 2026, 00:54 UTC.

### 2026-12-26 · Board v4 measurements and non-drawing tests

Compared P1, P2, P3 and the replica sources with the signed 4K control at `7b2a3ed1`. Recorded the projected counter fit, toggles, side pattern, carbon, type and slip correction in research pass seven. Added two test-only modules. The falling-cut case first reproduced a warning interval that collapsed while the old shift point was above the new cut. The model now resets it immediately. All 21 scoped Rust tests passed, including the first rising pair, top gear and all three limiter styles. The drawing, assets, driver and existing approvals stay unchanged. Board v4, the change panel and the in-game checks remain open.

### 2026-12-28 · Power readout and carbon evidence

Checked the 26 December studies and all six plates against signed `383fa6c9`. The seven original reference files and both held lamp pairs still match the private evidence. Recorded the diagnostic’s 13-frame delay after lift, the separate carbon seeds and the G04083 and P2 reflection measurements. The available exports stop at v3. Board v4, the original capture record and the combined car-aware review remain open. No change to active behaviour, art or visual approval.

Added the [power experiment](power.rs) under `cfg(test)`. All 26 Valkyrie module tests passed. The 216-frame replay preserved both zero-watt lifts. Across six 117-frame runs with a nonzero release, the first released frame showed the ordinary reading with its threshold intact. Driver recognition of the held value still needs review.
