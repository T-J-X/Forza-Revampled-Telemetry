# RetroCyber: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-21 · Named a pattern-setter
The catalog names RetroCyber one of the pattern-setters (`docs/PROGRESS.md` decision log, 2026-11-21).

### 2026-11-22 · Catalog row and scaffold
Commit `33dcc78a` (Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness).

### 2026-11-23 · The octagon-tube build
Commit `9c4fb993` "RetroCyber: build the Sci-Fi VFD pattern-setter (cockpit + hood)": an octagon tube with chevrons, built before the 2026-11-27 rules. Its first Penpot boards stay on the page as "superseded · ...".

### 2026-11-28 · Rebuild thread "Rebuild RetroCyber as the Supra A70 dash" opens
Slot D, branch `claude/project-thread-191tnq`, PR #9 (opened 03:36 UTC). `65a26bff` (rebuild as the Toyota Supra A70 Panoramic Digital Meter: first build and research), `aea75067`, `0fc04ae4`, `6a0e0ee0` (the Blender surround with a ComfyUI grain), `c880833e` (logo zone under the tach legend), `0ee979c4` (README and brief note). Penpot was held by other threads, so the code came before the boards.

### 2026-11-28 · First cloud asset build
`b2b3a60d`: the A70 surround (Blender, two lights per view) and the phosphor plate (ComfyUI) on the cloud 4090, 03:45 UTC, $0.097.

### 2026-11-28 · Direction check
Frozen expectations 03:20 UTC; check 03:55 to 04:20 UTC on lavapipe renders, posted 04:20. Cold reviewer seed 1928 (PC): gear 8 of 8, speed 8 of 8, rpm zone 8 of 8; "Don't know." on the car (V13 no); R1 "Same", R2 "Different". Twelve findings. Fixes: the gear stays white on the limiter for 7:1 and the G readout grows (`be612fd8`, `7930b12b`); the lens face true black (`e003c20d`); a printed divider instead of window boxes, six larger pods, the red-zone line and limiter tick, the white gear ghost (`126a98d6`); the A70's stepped panel outline (`e093d1bc`). Tolerance changes logged for F8 (04:05) and F6 (05:12). Decision go with changes.

### 2026-11-28 · TJX chooses "local"
The stepped-outline surround is re-rendered on the PC's own card at 05:27 UTC, no cost: TJX chose "local" (`HANDOVER.md`, "Assets and masters"). Commit `1b3ce71c`.

### 2026-11-28 · GPU work
`1aa00e5a` (the surround on its ring only, glow without bloom, the tach holds its peak), `9447c0f7` and `a1fd67c8` (mesh zones only where phosphor lights). On the PC's card every state reached 0.423 to 0.487 ms at `a1fd67c` (from 0.66 to 0.74 ms at `7930b12`). Live bench share +0.032 ms (06:42 to 06:48 UTC). `ecf889eb` (rust review fixes), `43f7d8a8`, `64a3c985`, `1f155947`, `6ddd976e`, `07e02c5d`, `c24f52f2`, `42446388`.

### 2026-11-28 · Closing review
Cold reviewer seed 1929 at 07:00 UTC (packet rendered at `43f7d8a`): "Don't know."; R1 and R2 "Different" in both orders; rpm zone not given on 3 of 8. Fixes in `f5a33f2d`: the bracket's strobe timed from the limiter so it opens on its on phase; a bolder red-zone line and limiter tick; goldens and shots from the cloud render. `design:design-critique`, `design:accessibility-review` and `rust-review` once each. Reported noes: V5, V13, V15. Handover `471f128d`.

### 2026-11-28 · Penpot boards
07:15 to 07:35 UTC: eight state boards and the motion notes on page `07 · RetroCyber`, drawn from the dash's `Geom`; V16 checked board against render (`f8262f1b`).

### 2026-11-28 · Merged
PR #9 merged 07:55 UTC. No six-lead review panel: the dash merged before the panel became mandatory and is listed in `BEFORE_THE_PANEL` (`tests/review_panel_gate.rs`).

### 2026-11-28 · Retro wish
On the SkylineR34Mfd research TJX set the Retro category's bar: "Yes these old school ones that look realistic is what I'm looking for", "Retro" (10:53), and "Yes and you can change for example needle color etc" (10:55) (`CATALOG.md`). The Retro rule (DESIGN_BAR §3) now asks this dash for OSD colour keys it does not have.

### 2026-11-29 · Logo zone
On `main`, `cdfe6e3d`: the OSD's custom name shows in every dash (LogoZone Brand / Name / Both).

### 2026-12-01 · Audit
`D:\FH6\audit\2026-12-01\findings.md`, section RetroCyber: over the GPU limit at p50 0.506 ms, p99 0.512 ms; the VFD look convincing on the speed and rev bar; unlit segments as near-invisible smudges; the upper rev block at 6 to 9 reads as a leftover; the white gear breaks the VFD colour set. TJX: "Seriously make sure all threads are correct alot of work looks like shit" (the audit's header).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive". Copied to `D:\FH6\dashes\retro_cyber\`: the main checkout's `mockups\retro_cyber-handoff` and from the worktree `%USERPROFILE%\Documents\fh6-worktrees\retro_cyber`; `research\` holds the research note, handover, README, spec, references and the branch copy; `masters\` holds the branch's runtime files; `renders\` holds the renders, the main goldens and the handover shots; `boards\` is empty.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\retro_cyber\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\retro_cyber\research\references\`, and everything else to `D:\FH6\dashes\retro_cyber\masters\google-drive\`. On Drive the folder held: `comfyui`, `retro_cyber_penpot_boards.zip`, `retro_cyber_penpot_cockpit_02_export.png`, `retro_cyber_surround_cockpit`, `retro_cyber_surround_hood`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 · Design sign-off board review: sign-off no
- By the thread "Design sign-off board" (TJX, 2026-12-01: "we want another thread with the best ui / ux / design reviewers to sign off auo to github"). Reviewed once, on 1:1 crops of the 4K review set of `main` 5fbe5a14 (rendered on the RTX card on 2026-12-01; `D:\FH6\dashes\retro_cyber\renders\RetroCyber\`), by a blind cold reviewer on a logo-masked packet, the design director, the HMI/UX lead, the research scout and the technical artist, then a checker who opened the evidence of every finding again. Findings and yes/no answers only.
- Result: `DESIGN SIGN-OFF RetroCyber: no`, 36 confirmed findings: [issue #102](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/102). 36 findings are confirmed, among them: at the limiter the shift pods are dimmer than the tach and the G readout (p95 0.189 against 0.494 and 0.765), the printed labels measure about 2.4:1, the tach shape, the red zone and the bar hues depart from the Supra A70 meter with no logged change, the lens shows no reflection and the phosphor plate cannot be seen in the render, and the dash has no Retro OSD colour key.
- Latency of that review set: GPU 0.506 ms p50, 0.512 ms p99 over the 60-frame sequence (limit 0.5 ms). The board's own live bench that day received no telemetry and is recorded as not assessed (`D:\FH6\board\LATENCY.md`).
- Review images, seat reports, the checker's answers and the issue text: `D:\FH6\dashes\retro_cyber\review\`. Rework: queued (reworks run one dash at a time).

### 2026-12-15 · Car-aware revs adopted
Branch `claude/revs-adopt-11`. The red zone starts at the car's shift point: the printed red line from `sig.shift_rpm`, the red numerals from the first thousand at or past it (was the nearest thousand); the limiter tick and the tach's bounce hold key on `limiter_rpm`. The bracket pods use `ShiftLights::update_split` with the tokens' hysteresis: steady in the shift colour from the shift point, strobing (or breathing in reduced flash, on the limiter's clock) only on `sig.on_limiter`, nothing under `no_shift_cue`; the gear halo warms on the limiter itself. Form unchanged. Goldens rewritten on lavapipe: all eight (`RetroCyber_01`..`04` and `RetroCyber_hood_01`..`04`: the review car shifts at 8,439, so the 8 is no longer red and the red line starts at 8,439). Crop pairs: `D:\FH6\dashes\retro_cyber\review\revs-adopt\`. Owed (spec 6.x form items, not done): the pod deletion. Penpot before/after board, Lead · Design's R0 and the six-lead panel are owed. Details: `HANDOVER.md`, "Car-aware revs adoption (2026-12-15)".

### 2026-12-22 · Modern lettering
Branch `claude/modern-lettering` (TJX, 2026-12-22: "Way better font", "Just fucking modern"). The printed words and numerals are Saira 700, a heavier and wider print like the panel print of the time. The tube's segments are unchanged.

### 2026-12-27 · Stepped A70 surround in the inactive recipe

The #102 rework now has the moulding profile from [TASK.md](TASK.md) item 2 in the Asset Forge development copy. The shoulder, ledge, raised land and wall follow the original lens outline within the R2.5 widths of 21 px and 17 px. The gunmetal lip is unchanged. New tests cover the band dimensions, both mesh seams, chord error and the lip seat. [DEVELOPMENT.md](DEVELOPMENT.md) records the PR #168 preimages and the isolated test route.

The active recipe, cluster and assets did not change. No plate was rendered or approved. The specialist correction, R2.6 sheet, four surrounds and phosphor review, glance check for F23 and panel remain open under #290.

### 2026-12-28 · R2.6 sheet for #102

The [private comparison](SKILLS.md#r26-sheet) places the A70 bench, both R2.5 views and the proposed board at native size. All 21 placements match their source crops. Both offline readers verified the 2 px print shift and identical Steady and limiter-on images. Both exceeded at least one local flash dimension. The sheet awaits Design. The active build, archived generator, R0 and rejected v2 plates are unchanged.
