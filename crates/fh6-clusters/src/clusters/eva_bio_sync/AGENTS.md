# EvaBioSync: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `EvaBioSync`, `eva_bio_sync` (`ClusterTheme::EvaBioSync`, display name "EVA Bio-Sync") |
| Build #, catalog row | 64, catalog row 21 (kind: rebuild) |
| Category, shelf | Sci-Fi, shelf 6 of 8 |
| Family | Sci-Fi (FUI / film dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, the Philips IntelliVue MX800 bedside patient monitor, with bioreactor controllers and aerospace honeycomb panels as dressing |
| Views | cockpit only |
| Pattern-setter | no (the Sci-Fi pattern-setter is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note, a pre-build kit is on `main` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it. The v1 cluster of this row is readable at commit `21e8a06` (`crates/fh6-clusters/src/legacy/eva_bio_sync.rs`); the brief says its direction echoed a well-known anime UI, so read it only to know what not to repeat.

## Who leads

Design Council hat **3C** (sci-fi, retro, synthwave and abstract; phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root `AGENTS.md` Agent 3C names `RetroCyber` and `SynthwaveOutrun` and gives a VFD mandate; this dash belongs to the family's other dialect, FUI and film hardware: hairline structure on the 24 px dot lattice, procedural geometry, rationed greeble, one graphic language.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens (`RetroCyber` is the family's) and Drive `eva_bio_sync\references\` before Penpot; `kit-and-prebuild-reuse-gate` over the pre-build grain.
- DESIGN_BAR §4: only the 14-pod strip strobes; unlit cells are neutral rims at alpha 22 and must stay at or below 0.20 relative luminance with the capsule rim; alarm priorities show as steady colour and asterisks, never as a flashing area.
- DESIGN_BAR §5: asset vetting at 1:1, the envelope (a 44 px flat-to-flat wing overflows 1440 px, see below), gear `10` in the 300 px hexagon, primary-source constants (Gillespie, DGM10), lavapipe goldens.
- Family spec `sci-fi.md`: one graphic language, rationed greeble, glitch only as an event, the screen as a 3-state machine; "Is not" a flat framed rectangle, always-on scanlines, rainbow bargraphs, cyan-magenta-yellow at equal weight.
- Target `concept`: one benchmark (the IntelliVue MX800); the thread searches the web first. Originality: the dash names, quotes and imitates no anime, film franchise, character, logo or screen design (RESEARCH.md, Originality).
- Sci-Fi category, "A render must show": a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance.
- "Real geometry and maths" row: the single-track (bicycle) model, expected yaw rate r = V δ ÷ (L + K_us V²); neutral steer with L = 2.7 m gives a gain of 11.11 per second at 30 m/s; hexagon ring k holds 6k cells.
- Pre-research corrections that win over the brief: yaw rate and combined slip are decoded since main `60c99c9` (check C); a_lat ÷ V stays as a labelled fallback; wing counts are 84 cells (2 × 14 × 3) or 90 (rings 4 to 6); a 44 px flat-to-flat cell overflows the 1440 px envelope (the board decides); the steer-to-wheel scale is unconfirmed (the game sends no lock angle).
- The glass rule and the Psychedelic/Abstract colour law do not apply.
- Brief's Risk line: drop every borrowed name, glyph and styling; some 84 cells read slower than a bar, so the fill follows one fixed mirrored spine and rank 1 is carried by the strip; about 0.2 ms with bloom on the lit cells only.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family and category, Sci-Fi: none recorded in tjx-verdicts or the catalog.

On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27); "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- Any echo of an anime or film UI: no borrowed names, glyphs, hexagon warning styles or colour schemes (the v1 direction).
- A flat framed rectangle or flat vector hexagons: the cells, capsule and pod caps are rendered hardware (Blender), the culture plate a ComfyUI surface; procedural-only was rejected (tjx-verdicts, 2026-11-23).
- Ornamental glow: only lit cells bloom; the scope is unglowing.
- Flashing alarm areas (IEC rates shown as steady colour and asterisks).
- 84 cells that read slower than a bar: the strip carries rank 1.
- Its siblings: `RevueltoCorsa` shares the 300 px hexagon pod idea (RESEARCH.md §8, one hexagon set serves both, so the two must still read apart); `NeuralCyberSynapse` has its own neuropil plate, distinct from this dash's cell-culture plate.
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton (gear lens in the middle, plain speed text, a row of beads, a wordmark), bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "Phase-lock" in `mockups/EvaBioSync/` and its sequence: demand (steer through the bicycle model, MODEL) and response (yaw rate) fuse into one line with grip and SYNC reads high; in a slide they split and the gap shades caution, with US/OS labels; under braking below −0.2 g barrier rims expand from the capsule (at most 0.8 Hz recommended); upshift sends one hex ring outward in 150 ms; at the limiter only the strip strobes and the capsule rim holds steady accent.
- Cockpit only, inside 1440×560 (the cell size settled on the board).
- Unit tests assert, without a GPU: gain 11.1111 1/s at 30 m/s neutral; 5.0817 1/s at K_us 2 deg/g; steer 13 at 30 m/s gives δ 0.057427 rad and r 0.29182 rad/s; the 1.0 g cap 0.32689 rad/s at 30 m/s; V 10, steer 64 gives r 0.92511 rad/s; V 50, steer 5 gives 0.09521 rad/s; SYNC 70% for slips [0.2, 0.2, 0.4, 0.4] and 0% for [1.3, 0.9, 1.1, 1.0]; ring k holds 6k cells and rings 0 to k hold 3k(k + 1) + 1.
- Recognisable parts: two honeycomb wings three cells deep sweeping up from a 300 px pointy-top hexagonal gear capsule (Saira Condensed 800, cap 210), a 36 px 14-pod strip capping the wings, speed (Saira Condensed 700, cap 100) under the capsule, a hex-framed dual-trace scope with an erase bar, a SYNC numeric with its limit beside it.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\eva_bio_sync\references\` with `SOURCES.md`; direct Commons URLs in RESEARCH.md §2 | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · EvaBioSync` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Pre-build kit | `assets/clusters/eva_bio_sync/prebuild/` (`manifest.json`, `README.md`, `sheet.png`) | on `main`; `cell_nucleus_grain` is master-only (4096², seed 640001) |
| Masters | `D:\FH6\dashes\eva_bio_sync\masters\` (Drive as fallback) | empty |
| Recipe | `tools/asset-forge/src/recipes/eva_bio_sync.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows for the pre-build files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed`; RESEARCH.md §5 lists what it gains |
| Goldens | `tests/golden/images/EvaBioSync_*.png` | 4 scaffold goldens (cockpit) |
| Handover shots | `docs/handover-shots/cluster-eva_bio_sync-*` | none |
| Renders | `mockups/EvaBioSync/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\eva_bio_sync\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 4 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
