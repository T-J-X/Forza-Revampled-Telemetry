# SimInputTrace: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-27 · Scaffold goldens for the code re-cut
Commit `49124801` wrote scaffold goldens for the 64 scaffold dashes, this one included, in both views.

### 2026-11-28 · Code re-cut: a new dash
Commit `2d1f114a` (72 dashes in 9 categories, 24 new scaffold modules) added this dash: Motorsport category, Race Dash family, build #31, catalog row 59, cockpit and hood. The brief records TJX's request of 2026-11-28: "some more sim like".

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` (batch 2: manifests, READMEs, sprites), `e59abb14` (batch 3: computed surfaces) and `ecc75e5e` (batch 3b re-render: swatch exposure, lit LEDs) added `assets/clusters/sim_input_trace/prebuild/` with `dark_anodised_carrier`, `shift_led_32_off`, `shift_led_32_on` and `antiglare_matte_grain`. RESEARCH.md section 8 names PR #18, branch `claude/project-thread-ib67x9`, as the kit's source.

### 2026-11-28 · Pre-research
Commit `016a9617` added `RESEARCH.md`, written by the thread "Research the upcoming dashes ahead". It names the irdashies Input widget as the benchmark, replaces "sampled once a frame into 512" with 64 Hz time bins, asks for a 1024-bin ring and an LED row in the hood view, estimates three naive polylines at about 4.3 ms, and lists three LIBRARY GAP lines.

### 2026-11-28 · Brief and spec corrected
Commit `f21404ad` swept the pre-research corrections into the catalog brief and `spec.md`; `796a0c62` and `77339b13` merged `main` into the pre-build branch.

### 2026-11-30 · Goldens on lavapipe
Commit `b9e65d5f` regenerated every golden on lavapipe in WSL, these eight scaffold goldens included (TJX, 2026-11-30: "WSL lavapipe here").

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its cross-dash section on concept dashes applies as a warning (see AGENTS.md).

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" from the fact packet, `RESEARCH.md`, `spec.md`, `README.md`, the audit and the shared rule files. No thread, branch, pull request, board, render, bespoke asset or TJX verdict of its own exists yet. The fact packet's "Local work found" section lists nothing local to copy. The FH6 drive folder `D:\FH6\dashes\sim_input_trace\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `references\` (irdashies, Marble Trace and SimTrace images with `SOURCES.md` and `FETCHED.md`), `masters\prebuild-worktree\computed\` (`aluminium_fresnel_lut` and `antiglare_matte_grain` masters) and `renders\goldens-main\` (the eight scaffold goldens); `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\sim_input_trace\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\sim_input_trace\research\references\`, and everything else to `D:\FH6\dashes\sim_input_trace\masters\google-drive\`. On Drive the folder held: `hero_prebuild_sim_input_trace_dark_anodised_carrier`, `hero_prebuild_sim_input_trace_shift_led_32_off`, `hero_prebuild_sim_input_trace_shift_led_32_on`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Board r4 on Penpot, R0 re-check filed
The dedicated chat "Build SimInputTrace dash" took the dash from orch-motorsport at 07:08 UTC. TJX in that chat: "if penpot free then go for it". It placed the four r4 limiter boards (RL13 fix: only the white-hot tip strobes, 27x27 px cockpit / 23x25 px hood; LIMIT label) on page 07 · SimInputTrace and filed the re-check request 20261216-0754 with Lead · Design. Flash audit: yes in both views.

### 2026-12-22 · Boards r5, r5.1 and compact pass R0
TJX ended the hold of 12-16 (through the project-organising chat). r5 finished the housing, the print and the logo zone; Lead · Design passed it at 07:09 UTC and asked for one print change, so that this dash and SimPitWall do not read as one: only the numerals over the lenses stay. r5.1 carries it, with the speed at cap 84 and the name in the wide face. The compact layout (1200 x 540 units, 6 s of trace) was drawn the same morning. All three passed at 07:48 UTC, four yes (`D:\FH6\dashes\sim_input_trace\boards\r5.1_review_orch-reviewers\FINDINGS.md`). Two notes came with the pass: a shift number fades out over its last 40 px, and the limiter's look holds for 0.5 s.

### 2026-12-22 · Two shared changes for this dash
Agreed with the Coordinator, each a draft pull request: 179, `Cluster::keeps_over_view_change`, so that a change of camera no longer empties the trace; 182, `Cluster::history` and a driven run-up, so that a review still shows a real past instead of a flat line. WindshieldHud, TreadSeismograph and Lightpainter asked to use the second one too. The one red test on both came from PR 177 (hidden dots under TeslaAdas's G ball) and was corrected there (1015367c).

### 2026-12-22 · Logic, layout and recipe
Draft pull request 186. `trace.rs` (the chart: bins, shift marks, gaps, overlaps, coasts, limiter stretches, breaks), `revs.rs` (the rev rule's stages) and `geom.rs` (both layouts), 48 tests, no drawing yet. The kit's limiter hold (PR 183) replaced a timer of this dash's own on Lead · Design's word, and with `no_shift_cue` the rule stays dark until the limiter (RL17). The plate recipe has one scene for each of the three layouts, a hard-coat macro, light sprites and a brightness check with a measure of the metal's fall-off. The checks run on GitHub now: commit `60f3d9d8` passed lint, the recipe's tests and every other test but PR 177's.

### 2026-12-22 · What a moving chart shows: board r5.2
The project-organising chat's draft of this page set pointed out that r5's flash audit had held the chart still. Computed: the 45 degree stripes of the limiter lane change 12.6 times a second in one pixel as the chart moves, those of the trail braking 9.8 times. Board r5.2 shades along the travel, keeps the second lines still on the glass under their printed labels, draws shift marks 2 px wide, turns a left turn upward as the benchmark does, draws nothing for a pedal that is up, begins the chart 6 px inside the glass, and shows two states no board had: a flat upshift and both pedals down at once.

### 2026-12-22 · Board r5.2 goes to Lead · Design; a trace in pieces
Measured on 78 moving frames, red over three changes a second falls from 7,153 px to 0 under trail braking in the cockpit and from 2,321 px to 95 on the hood's limiter. Checking the stills at 1:1 and at 960 x 540 found four more faults: a shift number ran into `LIMIT` (it fades out now), the overlap's bracket cut the throttle line (it lies under it), `COAST` sat on the steering line on the hood (it stands lower there), and the times read 4.2:1 (they have `COAST`'s style, 4.9 or more). `line.rs` cuts a trace into short draws, each in its own whole columns, so that no joint shows; its test lets no pixel tell a piece from the whole line.

### 2026-12-22 · Board r5.2 in the logic
`geom.rs` has r5.2's glass and paper: the live end 6 px inside, the second lines still, a left turn up, both brackets, the limiter lane's lines on whole pixels. `shade.rs` cuts the lines of trail braking where the brake's line crosses them; `reading.rs` holds the number over a pedal's bar to four readings a second and at most three flashes, whatever the driver does. 73 tests, among them: two shifts 8 s apart stand 1000 px apart at 60, 120 and 144 Hz, and every mark moves by the same distance in a frame. The reuse gate before the plates is answered in `RESEARCH.md` 12.6.
