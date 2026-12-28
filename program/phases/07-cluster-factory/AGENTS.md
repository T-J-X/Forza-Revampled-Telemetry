# Phase 7 agents (setup chat and every cluster thread)

The rules every dash shares are in [`crates/fh6-clusters/src/clusters/AGENTS.md`](../../../crates/fh6-clusters/src/clusters/AGENTS.md) (2026-12-21): read them before a dash's own folder. This page says who leads what.

**In Codex Cloud**, use the [current handoff](../../orchestrators/README.md#cloud-dashboard-qualification) and [category folders](categories/) to assign the work below. The [recovered notes](../../../recovery/claude-catalogue-20261226/orchestration/) are a dated snapshot. An old chat ID, closed finding or resumed session does not clear a hold. Check [the open design decisions](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) and the latest ruling in the dashboard folder. Keep unsupported review seats marked `NOT ASSESSED` and the panel open until the six leads and checker have reviewed the evidence.

| Lead | Mandate |
|---|---|
| **Agent 3 · Design Council:** the director for the cluster's family leads | Classic analog and horology, plus GT7 and motorsport: **3B**. Liquid Glass, spatial and glass: **3A**. Sci-fi, retro, synthwave, psychedelic and abstract: **3C**. ADAS, HUD and AR navigation: **3D**. The director owns the Penpot page, the signature moments and the design section of the closing review. |
| **Agent 2 · Rust Systems & Graphics** | Implements on the kit: allocation-free, under 0.5 ms GPU, springs and smoothing tuned for instant feel. Builds the motion with `instrument-motion`. |
| **Agent 5 · Technical Artist** | Bespoke assets through asset-forge recipes, ComfyUI textures first and the final 3D in Blender, plus fluid flipbooks and flow maps. Rendered hardware is held to TJX's film with `film-grade-hardware`. |
| **Agent 1 · HMI/UX** | Glanceability under 150 ms, rank order, binnacle fit, hood variant, logo and custom-name zone. |
| **Agent 4 · QA** | Golden images, perf numbers and the handover evidence. |
| **Agent 0 · Research Scout** | Step 1 of every dash: the real display from real sources, written to `RESEARCH.md`. |

TJX is hands-off (AGENTS.md rule 12): the thread's self-review with the review skills and agents stands in for TJX's direction check and sign-off, and TJX's own words win whenever TJX answers. The family director leads the design and its direction check, and QA owns the evidence for the closing review.

**Organisation (2026-12-09).** The Project Lead runs the programme, with Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk as its staff, and the Tools chats (ComfyUI, Blender, Penpot, Asset check) own the tools; the roster with session ids is `program/orchestrators/README.md`, "Chat ids". The category order is Motorsport, Hypercar, Apple Vision, Supercar, then the rest. Every 4K master passes Tools · Asset check (A1 to A12) before a dash uses it. The rev limiter is built into the dash's own form, never a separate row of dots or pods (the root `AGENTS.md` rev-limiter law). The OSD lists only shipped dashes.

**The orchestrators' manuals (2026-12-09)** live outside git, on the FH6 drive, and are not copied here: `D:\FH6\orchestrators\ORCHESTRATOR-AGENTS.md`, `ORCHESTRATOR-SKILLS.md` and `orch-<category>\*.md` (the category orchestrators' own AGENTS.md, SKILLS.md and STATUS.md). A dash thread asks its category orchestrator; the orchestrator follows those manuals.

**The six-lead review panel (TJS, 2026-11-28; run in parallel since 2026-12-09).** At every dash's closing review, before the merge, each of the six leads above is one reviewer: a fresh agent with that lead's mandate, all six at once, and then one agent that checks their findings against the evidence (`CLUSTER_PROMPT.md` step 10 and line 40, `docs/DESIGN_BAR.md`; the briefs and per-lead quality-bar skills are in `fh6-visual-review`'s `references/panel.md`). Each gives findings and yes/no/NOT ASSESSED answers once, never a score or a verdict.
