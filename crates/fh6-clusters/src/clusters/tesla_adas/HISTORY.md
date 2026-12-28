# TeslaAdas: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Named a pattern-setter
The catalog names TeslaAdas one of the pattern-setters (`docs/PROGRESS.md` decision log, 2026-11-21).

### 2026-11-22 · Catalog row and scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness).

### 2026-11-23 · The old build
Commit `0c6269ee` "clay-and-light ADAS cluster (glTF scene, brake dive, upshift wake, rolling gear pill)", then critique rounds and a materials pass: `c5f7b621` (kit mesh-rebind guard, handover), `ef43f6d1` (Blender underglow pools, ComfyUI horizon haze), `f39c9e43` (yaw-atlas pools, ComfyUI asphalt plate, contact shadows), `3480a8af` (Blender car sprites and LED caps), `49244d00` (lit LED caps, feathered road, haze), `0de430ff` (clean pass, catalog ✅). Built before the 2026-11-27 rules; its handover is in git history.

### 2026-11-28 · Rebuild thread "Rebuild the Tesla ADAS dash" opens
Branch `claude/project-thread-r828zb`, draft PR #7 (opened 03:20 UTC). The board on Penpot page `07 · TeslaAdas` came before any code of this build (`HANDOVER.md`, "Board and code").

### 2026-11-28 · Research and the first build
`f3f14966` (step 1: research on the Model S/X driver display), `bf8efc38` (step 2: the dash from the ground up, Japan-inspired), `cb4a828c` (step 3: first-render fixes and the tunnel lights plate), `faab38f1` (darker lead car, research matched to the build, frozen expectations), `3f7e93e6` (fallback car turns with body slip; README).

### 2026-11-28 · TJX: Japan-inspired
"make it japan inspired as we are in horizon 6" (TJX, 2026-11-28; `RESEARCH.md` change M; also in the transcript of a PC-side helper session of this thread). Taken as Tesla's display on a Japan-market car on the Bayshore Route at night: NEXCO lane lines, orange delineators, keep-left traffic with a kei box, two-language labels, 止まれ on the road.

### 2026-11-28 · First cloud asset run
Run on the RTX 4090 lane: font, night (ComfyUI tunnel plate), ego, parked and traffic jobs all passed (`37464868`); $0.129.

### 2026-11-28 · Direction check
Expectations frozen 04:58 UTC. Cold look 05:19 UTC (round t7); premortem "a toy car on a grey slab". Cold reviewer (packet `mockups/blind/15/`): gear and speed first; "Don't know" on maker (V13 no). Fixes in round t8: the road as a pool of light, contact shadows, softer path, short parked fade, centred figures, full-ink figures, rev grey, figure hysteresis (`702cbd10`, `2367f8d5`). Decision go with changes. Handover entries `5ce152ae`, `041d979c`.

### 2026-11-28 · Second and third cloud runs
`355c97cf` (recipe: shut lines on every car, dimmer tunnel card), `09ae6da4` (second run's car images), `c0cbd134` (neutral tunnel reflections: the closing cold reviewer read the orange streaks as wood grain), `8bbd3826` (third run's car images, goldens and handover shots). Lane spend for the thread $0.391; lane total $2.64 of $50.

### 2026-11-28 · Closing review and merge
Round t9 reviewed 06:05 to 06:40 UTC; second cold reviewer run ("Don't know", V13 stays no); `design:design-critique`, `design:accessibility-review`, `rust-review`. GPU 0.081 to 0.434 ms (hood drift the highest). Live bench share 0.147 ms p50, then a repeat bench under 1 ms app p99 (`9e70dd7c`, `7a572731`). Goldens made on the card (`goldens_v4`). PR #7 merged 07:39 UTC (merge `7a57273`).

### 2026-11-28 · Telemetry rework thread "Rework Tesla ADAS dash for real telemetry"
"Yeah that can be reweworked ASAP to be accurate" (TJS, 10:52). Branch `claude/project-thread-23rvzt`, draft PR #33 (opened 11:10 UTC). `e6047015` drives the scene from the full FH6 Data Out list (driving line, AI brake difference, rumble and puddle flags, combined slip, lap data); every new drawing is off at zero and the frame at zero is bit-identical to the merged build. Code only, on the existing look; no board, ComfyUI or Blender work (new visual work waited for LIBRARY DONE). `80063641` (handover).

### 2026-11-28 · Review panel and merge of the rework
Six-lead panel once on `8006364`, then the checker: 59 items, 55 confirmed (8 in part), one not confirmed. Fixes in `b29a57b9` (blue departure line, amber brake cue with edge lines, wet film cockpit-only, grip glow outside the body, lap line 18 px, race gate, 150 ms fades, unit tests, the gate scenario); record `1504c5f9`. Reported, not fixed: no live delta, the new fields unverified against goldens (check C), no board for the new states, no card GPU figure with the features on, and the pre-existing items in `HANDOVER.md`. Cloud spend $0. PR #33 merged 12:12 UTC.

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md`, section TeslaAdas: an untextured white ego box with striped glass and toy traffic; a black road with no surface or horizon; a pill row whose dark middle reads as a fault; Japanese labels "have no reason on this dash"; GPU p50 0.317 ms. TJX: "Seriously make sure all threads are correct alot of work looks like shit" (the audit's header).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\tesla_adas\`: the main checkout's `mockups\tesla_adas-handoff` and from the worktree `%USERPROFILE%\Documents\fh6-worktrees\tesla_adas`; `research\` holds the research note, handover, README, spec and the branch copy; `masters\` holds the branch's runtime files; `renders\` holds the renders, the main goldens and the handover shots; `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\tesla_adas\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\tesla_adas\research\references\`, and everything else to `D:\FH6\dashes\tesla_adas\masters\google-drive\`. On Drive the folder held: `before`, `boards`, `comfyui`, `goldens_v4`, `renders_v4`, `runtime`, `runtime_v3`, `runtime_v4`, `tesla_adas_ego`, `tesla_adas_parked`, `tesla_adas_traffic`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\tesla_adas\renders\TeslaAdas\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF TeslaAdas: no`, 48 confirmed findings: [issue #103](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/103). Reasons: after the upshift the shift strip's lit count falls while the revs rise, and its limiter off phase is the same as idle; the data labels are under 4.5:1 at glance scale; at the limiter the ego car measures brighter than the shift strip, it is about twice the reference size, and its paint reads as matte clay; bloom leaves the envelope plus 40 px in four states; and all four seats answered TV6 no, because it reads as today's Tesla S/X display.
- Latency of that review set: GPU 0.317 ms p50, 0.324 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\tesla_adas\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The shift line uses `ShiftLights::update_split` with the tokens' 120 rpm hysteresis: the steady shift lamp from `sig.shift_rpm`, the strobe only on `sig.on_limiter`, nothing of the shift under `no_shift_cue`; the limiter cue and the hero gear's pulse key on the limiter itself. The power scale still resets on a new `max_rpm` (an engine change). Form unchanged. Goldens rewritten on lavapipe: `TeslaAdas_03_redline_strobe`, `TeslaAdas_hood_03_redline_strobe` (the line's colour on the limiter is now the S5 shift lamp). Crop pairs: `D:\FH6\dashes\tesla_adas\review\revs-adopt\`. Owed (spec 6.x form items, not done): the gear pill's retirement. Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (the coordinator's order; Lead · Design's C1). The shift line takes the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at the full shift-lamp level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · The limiter look holds through a bounce
Branch `claude/limiter-held` (Lead · Design, 2026-12-22 11:03 and 11:19 UTC; rev-limiter spec, the note under RL13). An engine that drops off its limiter by 5 or 8% leaves the limiter state several times a second. The shared strip: the Strobe light still follows the limiter itself; in Breath and Steady the light runs on from its first limiter frame (`Signals::limiter_light_on`). New test: `assert_holds_through_a_bounce` (3, 5 and 8% at 8 Hz, and 5% in the top gear). No golden is meant to change.

### 2026-12-22 · The limiter gets its own picture
Branch `claude/limiter-look-strip` (PR 231), part 2 of the limiter light (Lead · Design, 2026-12-22 14:24 UTC: "PASS for BoschDdu, ValkyrieLmp1, VisionSpatialGlass, LiquidGlass and TeslaAdas, with five terms for the code."). Until now all 16 pills flashed on the limiter, over 952 px, in the colour of the shift.
- Shift: as before, all 16 steady in the shift lamp.
- Limiter: 14 pills turn the alarm red and hold. The last two on the right, beside the gear, go dark, and in each a white core of at most 42 px flashes. It follows the driver's limiter light: strobe, breath or steady (`common::shift::LimiterLamps`).
- The glow under the car turns the same red and holds. Before, it stayed violet on the limiter.
- The gear no longer pulses on the limiter, in any style.
- In the top gear no light says shift, because there is no gear to shift to; the limiter shows as in the other gears.
- After the change panel (22 December 2026): the red of the pills is 0.60 of the alarm red instead of 0.45, the light under the car stays at 0.45. The two white cores stand on black while the limiter holds, so that they show over a bright bonnet in the hood view too. In the top gear the pills go dark on the frame the look ends, where stage lights came on again for two frames.
Board: `D:\FH6\orchestrators\reviewers\limiter-style\board\strip\TeslaAdas\`, Penpot page "08 · Limiter look".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). The speed and the small figures are Noto Sans at 550, the weight measured on the photo. The units keep their capitals, as on the real screen, one step heavier (600) for the glance. Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.
### 2026-12-23 · TJX's own logo in the cockpit is held to 0.50 of its light
With TJX's own logo (PR 281, the menu's chat). Over the game's dash blocker it stood a fifth lighter than on the plain pictures (6.1:1 at the glance, level with the G, rpm and hp figures); `Geom::own_logo` holds it to 5.0:1 there. The hood view has no blocker behind it and keeps the light it had (Lead · Design, 23 December 2026, 01:23 UTC). A car's logo did not change.

### 2026-12-27 · Rev line tested before the board

On `codex/qualify-tesla-adas-7b2a3ed1` from `7b2a3ed1`, `mod.rs` loads `revline.rs` for tests only. The first run passed 24 tests. Independent review distinguished the 9,000 rpm control from the review car's 8,700 rpm cut. The revised TeslaAdas library run passed 26 of 26, including six rev-line tests. The tests replayed `review::sequence_frame` from 0 through 50 at 60 Hz.

- With shift at 8,439, frame 42 lands in fourth at 8,600 and remains on the limiter. Frame 43 at 7,510 releases it. Frames 44 and 45 both give 0.732193 fill, rising to 0.768157 on frame 50. At the separate 9,000 cut, 8,600 is below limiter entry.
- In a continuous cut, changing to top drops the gate without restarting the flash. The line stays full and the dots keep one fifth of their light in the dark half. The tests also cover Breath, Steady, the half-second bounce hold and 120 rpm shift hysteresis.
- Synthetic cuts of 4,500, 7,000, 9,000, 12,100 and 16,000 rpm include a one-gear EV with shift set to 14,400 rpm. Top gear and explicit suppression hide the approach and retain the limiter.

The study draws nothing. The December R0 covers the car-aware revs only. The replacement line still needs the board, motion evidence and change panel. The findings from #103 remain under #290.

### 2026-12-28 · Register the driving camera

Compared the two verified manual illustrations with the earlier cruise control from `7b2a3ed1` against source at `383fa6c9`. The [F14 measurements](RESEARCH.md#driving-camera-at-one-panel-width) preserve both body masks and separate the driving and parked views. The lane opens about 3.15 times as fast in the control. Of the three widths, 102 px is the first to try together with the road. No camera choice, rebake, runtime change or visual approval. The 48 findings from #103 remain under #290.
