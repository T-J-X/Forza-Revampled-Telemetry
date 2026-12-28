# Motorsport category: agents and rules

Written by `orch-motorsport` on 2026-12-01 (TJX, Project manager chat: "Clusters need sub sections with there catagoreys ... install all agents.md needed , skills , mcps etc"). Read with the repo's `AGENTS.md` (17 global rules), `program/phases/07-cluster-factory/AGENTS.md`, `CATALOG.md`, `CLUSTER_PROMPT.md` and `docs/DESIGN_BAR.md`. Where this file and those disagree, those win.

## The category rule
From `CATALOG.md`, "Categories": race, drift and track-day tools and sim overlays: data first, strict grids, input and timing traces, shift lights that behave like the real hardware.

A render must show:
- exact data on a strict grid, in tabular figures (no jumping widths, units aligned, one baseline per row);
- shift lights that behave like real hardware: the stage order, colours and count of a named device (GT7 meter, Bosch DDU, Fanatec / MOZA wheel row, F1 wheel), and the limiter strobe on the light row only;
- nothing decorative: every mark is data, a scale for data, or the hardware that carries it.

Motorsport dashes from another family (`Gt7HoodPro`, `Gt7CockpitPro` and `DriftGlass` are Modern Digital 2027) take the Motorsport trait and keep their own family's materials (`CATALOG.md`, "Glass, and the two glass categories").

## The dashes, in shelf order

Open a dashboard name for its task. Follow the [cloud workflow](../../../../orchestrators/README.md#cloud-dashboard-qualification) and check the current source before acting on older instructions. The state column records the December 1 handover.

| Dash | Build | Target | Family | Design Council lead | State (2026-12-01) |
|---|---|---|---|---|---|
| [Gt7HoodPro](../../../../../crates/fh6-clusters/src/clusters/gt7_hood_pro/TASK.md) | #3 | recreation | Modern Digital 2027 | 3B | merged; the design sign-off board re-reviews it |
| [BoschDdu](../../../../../crates/fh6-clusters/src/clusters/bosch_ddu/TASK.md) | #4 | recreation | Race Dash | 3B | merged; sign-off board rework `claude/rework-bosch_ddu` owns the housing, pods and chin; draft PR #47 owns the race page |
| [Gt7CockpitPro](../../../../../crates/fh6-clusters/src/clusters/gt7_cockpit_pro/TASK.md) | #22 | inspired | Modern Digital 2027 | 3B | not started; the one dash prepared ahead (pace rule, Update 3) |
| [SimPitWall](../../../../../crates/fh6-clusters/src/clusters/sim_pit_wall/TASK.md) | #49 | concept | Race Dash | 3B | not started; research ahead done |
| [DriftGlass](../../../../../crates/fh6-clusters/src/clusters/drift_glass/TASK.md) | #13 | concept | Modern Digital 2027 | 3B | building, paused; thread "Build DriftGlass dash", PR #24 |
| [SimInputTrace](../../../../../crates/fh6-clusters/src/clusters/sim_input_trace/TASK.md) | #31 | concept | Race Dash | 3B | not started; research ahead done |
| [Gt7ModularTripod](../../../../../crates/fh6-clusters/src/clusters/gt7_modular_tripod/TASK.md) | #40 | recreation | Race Dash | 3B | not started; research ahead done |
| [RackFocus](../../../../../crates/fh6-clusters/src/clusters/rack_focus/TASK.md) | #58 | concept | Race Dash | 3B | not started; research ahead started, paused |

3B (GT7 and motorsport) leads every dash here (`program/phases/07-cluster-factory/AGENTS.md`). It owns the Penpot page, the signature moments and the design section of the closing review.

## What each of the six leads owes a Motorsport dash
- **hmi-design-director (3B hat):** the shift-light stages and the strobe match the named device; the grid is strict; a recreation reads as its real display at thumbnail size.
- **hmi-ux-lead:** gear, speed and the light row read in under 150 ms at the cockpit anchor (1920, 1835) and the hood anchor (1920, 1760); traces and tables stay at rank 4 or below and never pull the eye.
- **research-scout-lead:** `RESEARCH.md` labels every fact Cited, Computed or Our reading; the named benchmark device is the one the board copies (GT7 manual pictures, Bosch DDU 10, irdashies Input widget, MoTeC i2 Pro, Cooke S4/i).
- **tech-artist-lead:** LED caps read as lit lenses at 1:1; unlit caps at or under 0.20 luminance (the prebuilt unlit LED sprite is about 0.33 and must be tinted down); carbon, anodised and black-glass parts read as material, not a grey outline.
- **rust-systems-lead:** traces in fixed ring buffers resampled by time (64 Hz bins), drawn in chunks, never a per-frame allocation; reuse `common/` (`ShiftLights`, `TachBar`, `race.rs`) and the kit's layer blur; the dash's CPU share under 0.3 ms.
- **qa-release-lead:** goldens on lavapipe in WSL, byte-identical twice; `dash_gates`; the telemetry matrix row; the review panel section in `HANDOVER.md`.

## Who owns what
- **Coordinator** (`local_af54e728-ae15-415e-8ee2-55a235a1033d`): creates and resumes build threads, one per merge; post-merge chores; shared-code requests in `common/`.
- **Design sign-off board** (`local_38403eb1-f5fa-4834-93f9-9e871005c602`): reworks of merged dashes (`claude/rework-*`).
- **orch-reviewers**: reviews on request through `D:\FH6\orchestrators\reviewers\requests\`; every cloud-returned build or rework goes there first.
- **orch-motorsport**: the state table (`D:\FH6\orchestrators\orch-motorsport\STATUS.md`), research and boards ahead, findings to building threads. It never edits a dash thread's branch and never starts or stops a thread.

## Open shared-code questions (for the coordinator)
- Lift GT7's readout, suggestion tile, lamp icons and strip maths out of `gt7_hood_pro` into `common/` before `Gt7CockpitPro` and `Gt7ModularTripod` are built.
- `ShiftLights` lights outside-in, or linear for a 16-pod row only; `SimInputTrace` (16, bands 6/6/4) and `SimPitWall` (14, left to right) need a change or a written departure.
- `TC_REAR_SLIP` in `common/race.rs` is still 0.15 on `main`; FH6's slip ratio is normalised (1.0 is the grip limit). PR #47 moves it to 1.0.
- `LapTracker` and `RACE_PAGE` reach `main` with PR #47.

## TJX's words about this category
- 2026-11-23: "build the real GT7 in-car multi-function meter" (the override on `Gt7ModularTripod`, `CATALOG.md`).
- 2026-11-28, on `Gt7HoodPro`: "its just clean"; "we already have Gt7HoodPro nearly finished id like some other variants of this as its just clean" (the reason for `Gt7CockpitPro`).
- 2026-11-28: "some more sim like" (the reason for `SimInputTrace` and `SimPitWall`).
- 2026-11-29, on another recreation (AmgOneF1): "nothing like the real life version": a recreation copies the real screen.
- 2026-12-01, quality audit chat: "Seriously make sure all threads are correct alot of work looks like shit".
