# PorscheAnalog: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Pattern-setter of the Classic Analog family
The Phase 3 catalog names `PorscheAnalog` a pattern-setter. Evidence: `docs/PROGRESS.md` decision log, 2026-11-21.

### 2026-11-22 · Scaffold
Phase 7 setup scaffolds every catalog dash. Evidence: commit `33dcc78a`.

### 2026-11-23 · Queued after the pilot
The Phase 7 setup closes with "cluster chats next (Gt7HoodPro, PorscheAnalog, BoschDdu)". The dash on `main` before the rebuild was a flat vector dial with a jewel visor (HANDOVER.md, "Before and after pair"). Evidence: `docs/PROGRESS.md` phase table.

### 2026-11-27 · Rebuild as rendered 992 hardware
Thread "Rebuild PorscheAnalog hardware dash" (its handover's name; the session is titled "Rebuild the PorscheAnalog dash"), branch `claude/project-thread-urfb8s`.
- [RESEARCH.md](RESEARCH.md) written from Porsche's newsroom, press kits, model pages and the 992 manual: 17 features, changes A to L (M later), gaps.
- Penpot page `07 · PorscheAnalog`, boards 01 to 04. Six asset builds; builds 3 to 6 on the cloud lane, 4 sessions, 29 min, $0.431.
- 17:22Z frozen expectations; 17:33Z to 17:39Z four reference screenshots collected; 17:42Z cold look; 17:53Z to 18:02Z cold reviewer ("Porsche 911, probably the 992 GT3"); 18:03Z `DIRECTION CHECK PorscheAnalog` posted; decision go with changes (12 fixes).
- 18:46Z closing expectations; 19:18Z to 19:26Z closing cold reviewer (gear read third: V4 no); 20:20Z to 20:23Z live bench (−0.023 ms CPU share); 20:42Z to 21:22Z final independent check (43 read-only agents, 39 findings, 37 survived, fixed or kept with reasons); 21:36Z goldens; 21:39Z final `preview-export` (0.308 to 0.393 ms GPU per state).
- Closing review: lines 30 and 34 no about past work (boards redrawn after builds 5 and 6; one golden run of about 8 s without the GPU lock); line 39 no (V4, V6, V8, V15). No TJX answer arrived in the thread.
- Commits `7a058503` (the rebuild) and `2f85973a` (handover). The pilot's close `a40b019` carried this thread's two CATALOG.md status lines to `main` 46 minutes early. The golden `PorscheAnalog_01_idle.png` was re-rendered when the golden harness set `CustomDriverName` to "TJX" (`docs/PROGRESS.md`, 2026-11-27).
- No six-lead review panel: the rule came on 2026-11-28; the dash is listed in `BEFORE_THE_PANEL` of `crates/fh6-clusters/tests/review_panel_gate.rs`.

### 2026-11-28 · Fix phase F and the emblem logos
- Fix phase F: a car greets its brand while the dial loads, and a Porsche shows the dash's wordmark meanwhile. Evidence: commits `f71ca144`, `d1b28767`.
- Emblem logos stand taller than the wordmark slot (Toyota 37 × 50 px instead of 15 × 21), on a "go" from TJS relayed by the coordinator. Evidence: commit `ea47b9ce`; merges `3f697d49`, `0467d3d1` (branch `claude/project-thread-czxgs6`); [HANDOVER.md](HANDOVER.md) "After fix F"; `docs/PROGRESS.md` known issue struck through as done.
- The session reported the fix merged into `main` and pushed as `6b08236` and resolved its thread (the session's last message).

### 2026-12-01 · Quality audit and TJX's verdict
- TJX, in the "Design sign-off board" thread: "yes because i looked back at the porshe cluster and thats amater hour".
- The audit (4K crop, mid cruise): dials overlap like stacked coasters; glossy plastic bezels; flat grey faces; the gear lens a black ball over the scale; the speed shown twice; a G dial of rings with hard-to-see BRK and THR arcs; GPU p50 0.396 ms, p99 0.399 ms. "Rework first." Evidence: `D:\FH6\audit\2026-12-01\findings.md`.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\porsche_analog\`: `research\` (HANDOVER.md, README.md, RESEARCH.md, spec.md, and `references\` with `SOURCES.txt` and four reference photos from the main checkout's `mockups\references\PorscheAnalog\`); `renders\` (the main checkout's `mockups\PorscheAnalog`, goldens from `main`, handover shots); `review\`. `boards\` and `masters\` are empty: no board export was found locally, and the Google Drive folder was not mounted.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\porsche_analog\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\porsche_analog\research\references\`, and everything else to `D:\FH6\dashes\porsche_analog\masters\google-drive\`. On Drive the folder held: `comfyui`, `far_ao_preview.png`, `far_beauty_0_preview.png`, `far_beauty_1_preview.png`, `far_beauty_2_preview.png`, `far_height_preview.png`, `far_normal_preview.png`, `hero_porsche_analog_far`, `hero_porsche_analog_hub`, `hero_porsche_analog_needle`, `hero_porsche_analog_pointer`, `hero_porsche_analog_side`, `hero_porsche_analog_tach`, `hero_porsche_analog_window`, `hub_beauty_0_preview.png`, `hub_beauty_1_preview.png`, `hub_beauty_2_preview.png`, `hub_height_preview.png`, `hub_normal_preview.png`, `needle_beauty_0_preview.png`, `needle_beauty_1_preview.png`, `needle_beauty_2_preview.png`, `needle_beauty_3_preview.png`, `needle_beauty_4_preview.png`, `needle_beauty_5_preview.png`, `needle_beauty_6_preview.png`, `needle_beauty_7_preview.png`, `needle_height_preview.png`, `needle_normal_preview.png`, `pointer_beauty_0_preview.png`, `pointer_beauty_1_preview.png`, `pointer_beauty_2_preview.png`, `pointer_beauty_3_preview.png`, `pointer_beauty_4_preview.png`, `pointer_beauty_5_preview.png`, `pointer_beauty_6_preview.png`, `pointer_beauty_7_preview.png`, `pointer_height_preview.png`, `pointer_normal_preview.png`, `side_ao_preview.png`, `side_beauty_0_preview.png`, `side_beauty_1_preview.png`, `side_beauty_2_preview.png`, `side_height_preview.png`, `side_normal_preview.png`, `tach_ao_preview.png`, `tach_beauty_0_preview.png`, `tach_beauty_1_preview.png`, `tach_beauty_2_preview.png`, `tach_height_preview.png`, `tach_normal_preview.png`, `textures_porsche_analog_dial_grain_neutral_580672d04e70_preview.png`, `textures_porsche_analog_dial_grain_neutral_6e1e34bfc22e_preview.png`, `textures_porsche_analog_dial_grain_neutral_e7b0f59013b8_preview.png`, `textures_porsche_analog_dial_grain_preview.png`, `window_beauty_0_preview.png`, `window_beauty_1_preview.png`, `window_beauty_2_preview.png`, `window_height_preview.png`, `window_normal_preview.png`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\porsche_analog\renders\PorscheAnalog\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF PorscheAnalog: no`, 35 confirmed findings: [issue #96](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/96). The dial faces are lifted grey and not true black (scale rings #2E2E2E, tach inner zone #131314), the needle and the shift lenses draw as flat fills, the shift ring goes green, amber, red and then white where the cited manual gives white, yellow, red, the ring blinks on, off, on across the upshift, the unit labels and small readouts are under 4.5:1 at the blur gate, and the Retro rule's needle, backlight and dial-face colour keys are missing. The checker answered 42 items: 22 confirmed, 13 confirmed in part, 6 not confirmed and 1 note. The 35 confirmed items are the task list below. The module has not changed since `ea47b9ce` (2026-11-27), so this review covers the build the verdict above is about.
- Latency of that review set: GPU 0.396 ms p50, 0.399 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\porsche_analog\review\`. Rework: started on branch `claude/rework-porsche_analog` (first in the queue, on TJX's verdict).

### 2026-12-22 · Limiter style: Strobe, Breath or Steady
Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The shift ring's crest lenses take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The limiter style only: the car-aware revs adoption is not in this change, so the ring still strobes, breathes or holds steady from the shift point. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished** and can only be reached by editing `config.json`. The limiter's new look, with its board, R0 and this dash's change panel, is part 2 (Project Lead, 2026-12-22 07:14 UTC).

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). Albert Sans instead of Barlow Semi Condensed: 700 on the dials, 800 for the gear, 600 for the speed and the words. Units are written hp, psi, g and mph. "1/min × 1000" is set without extra spacing, 4 px higher, clear of the 2 and the 0, and the plus beside the gear is 19 px (was 24) so that it stays as small as before. The speed's cap is 58 (was 66), so that "408" keeps 6 px from the 280 beside it. Numbers stand by the ink of their digits, so 118 is one figure and no longer 1 1 8, and only the last digit has a fixed cell: counting moves nothing (`Figures::Set` in the kit). A new gear stands whole on its first frame: no slide, no growth.

### 2026-12-27 · Axial section and isolated inputs

From signed `7b2a3ed1` on `codex/qualify-porsche-analog-7b2a3ed1`. The private E study closes the floor under the tube and corrects 17,664 inward-facing front facets. Blender reopened the packed scene with 12 meshes, 29,430 faces, four lights and three packed images. The [registration and seam checks](RESEARCH.md#axial-section-and-photo-registration) leave bar 0, the moving edge and the side fields open.

The library passed 65 scoped tests. Forge passed five scoped tests and the separate export. All proposed modules are test-only. No plate, type choice, driver view or visual acceptance is implied. The 2026-12-01 rejection still applies under #290.
