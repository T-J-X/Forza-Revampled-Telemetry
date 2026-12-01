# VernierLoupe: history

Rule: this log is append-only, dated and oldest first. From 2026-12-01 the dash's own thread (`Build VernierLoupe dash`) owns this file and adds an entry at every milestone: a board version, a render version, a review, the panel, the merge, and TJX's words. Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold
Phase 7 setup added the catalog, 48 scaffolds (this dash among them), the registry and the review harness (`33dcc78a`).

### 2026-11-28 · Re-cut and pre-research
The code re-cut put the dash in the Liquid Glass category, build #17, catalog row 31 (`2d1f114a`). The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (`aa656d74`): the Rolex Cyclops as the benchmark, the contact-magnifier law. The kit gained the contact magnifier (`1d456d2`) and the note was updated (`3d8c2713`). The catalog swept the pre-research corrections into the brief: a round loupe, ×2.5, no full vernier inside the loupe, no baked normal map (`f21404ad`). No pre-build kit: PREBUILD.md lists the dash as procedural only.

### 2026-11-29 · Thread start, step 1, board and module
Thread `Build VernierLoupe dash`, branch `claude/dash-vernier_loupe`, draft PR #55. Step 1 extended the research: B5 measured on the Drive photos, new sources (Porsche 550 hatch band, the Oblivion dot grid, slide-rule cursor patents), five-golden inspection, reuse gate, sibling check, board decisions (`8798fd21`). Penpot page `07 · VernierLoupe` with eight state boards, the module with 12 unit tests, the bespoke studio recipe and the shared `hero/studio.rs` helpers (`63b48a99`). Frozen direction-check expectations (`ca6c985b`); matrix row as `dash_gates` observes it (`91350b0b`). Paused for usage pacing (`3996771e`).

### 2026-11-30 · First build and direction check
First build rendered on the RTX card: GPU p99 0.515 ms in the sequence, 0.512 and 0.517 ms at the limiter (over the 0.5 ms limit). Cold reviewer once (packet seed 3117): gear, speed and zone 8 of 8; recognition "Don't know."; findings CR1–CR10 (an "0 RPM" readout, the loupe's square blue band and hidden numeral, speed digits over the pill's rims, a painted-looking gear highlight, an unlabelled G grid, dim limiter lights). The six-lead panel and the checker ran at the check; the checker went through 60 items and confirmed, among others, the loupe content not shaped to its field, the vernier past the rail and envelope, the fused pod bar outside the envelope, the carriage ahead of the data, the static gear-lens ring over the cap and the GPU over 0.5 ms. Decision: go with changes (`6dcd8dcc`, `8a12032a`).

### 2026-11-30 · Fix round 1
Boards `Cockpit · 02 fix round 1` and `Cockpit · 03 fix round 1` first, then code (`aa58ceaf`, `77d0ebe4`): the loupe's lit content only inside its field, micro hundreds through the loupe, the carriage on the data with no lead, the vernier plate clamped to the rail, a 4-cell readout, the speed under a bar magnifier with ghost 8s, the pods' dark phase fully dark, the static ring under the cap, GPU at the limiter 0.353 ms (cockpit) and 0.324 ms (hood). Studio re-rendered on the cloud lane: 10 min 36 s, $0.157 for this thread, $11.78 of the $50 budget spent after it. Not done: a lit line at the loupe's outline (a dome on black mirrors black there).

### 2026-12-01 · Closing audits and the Liquid Glass orchestrator
`VirtualLight::snap` noted as shared, and the kit's refraction leak handed to the coordinator (`50ede079`). One subagent ran the four audit skills and rust-review once: `KPR8` no (plate seam at u = 0.5), `AHP2` no, `AHP12` no (dotted loupe outline, dashed G-lens slip ring), `OOP2` no (pod bloom past the envelope), `OOP5` no (a static key glint at 0.367), `OOP6` no (hood parts with no backing over a white bonnet), `DGM2` no, `DGM6` no, `DGM8` no (the slip ring lost to colour-blind viewers), and rust findings R1–R7. Goldens were written once on lavapipe, uncommitted. The new Liquid Glass category orchestrator sent findings on the 07:10 renders (`D:\FH6\dashes\vernier_loupe\review\orch-lg\FINDINGS_2026-12-01.md`): the speed still a bevelled rectangle, two concentric rings in the loupe, its neighbours soft and doubled, a fragment under the loupe (kit), the loupe overhanging the rail end at the limiter, the loupe's "87" against a readout of 8680, and an empty binnacle. Fixes were in the worktree, uncommitted, when a network outage stopped the thread. The panel has not run at the close.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md`, crop of 2026-11-30: the loupe smears the scale it magnifies (a "2" where the rail reads between 4 and 5); the speed sits in a bevelled rectangle the family rules out; most of the binnacle is empty. TJX, 2026-12-01, on all threads: "Seriously make sure all threads are correct alot of work looks like shit" (same file).

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote AGENTS.md, SKILLS.md, HISTORY.md and TASK.md from the sources named in them, on TJX's request: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Copied to `D:\FH6\dashes\vernier_loupe\` from the local work found: the dash worktree `%USERPROFILE%\Documents\fh6-worktrees\vernier_loupe` (research, runtime assets, renders under `mockups/`) and `E:\fh6-scratch\vernier_loupe` (logs, benches, board exports, measurements), into `research\`, `boards\`, `masters\`, `renders\` and `review\`. Nothing was copied from Google Drive (not mounted).
