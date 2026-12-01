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
