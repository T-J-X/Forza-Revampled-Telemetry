# NeuralCyberSynapse: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `NeuralCyberSynapse`, `neural_cyber_synapse` (`ClusterTheme::NeuralCyberSynapse`) |
| Build #, catalog row | build #37, catalog row 23 |
| Category, shelf | Sci-Fi, shelf 5 (`catalog.rs`) |
| Family | Sci-Fi (its FUI / film dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car. `RESEARCH.md` names one real benchmark: the all-optical voltage-imaging map of a spike back-propagating through the dendritic tree of a CA1 pyramidal neuron (Nature Communications 2025, open preprint PMC10312650, Fig. 1d to 1f and Fig. 2g). It replaces the brief's Purkinje micrographs, which stay as look references. |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). No hood variant. |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3C** (the phase 7 `AGENTS.md` gives sci-fi, retro, synthwave and abstract to 3C). Root `AGENTS.md` writes 3C's mandate for the VFD dashes (`RetroCyber`, `SynthwaveOutrun`); this dash takes the family's other dialect, FUI / film: hairline structure, procedural geometry, a three-term neon light, rationed greeble, glitch only as an event.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens and the Drive `neural_cyber_synapse\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4:** the 16 boutons fill outside-in from 75% to 100% of shift rpm with 0 ms attack and switch on the threshold frame; only they strobe. The dark fibres at alpha 22 and the soma rim are static at idle: `visual-review static` must keep them at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** primary-source constants (`DGM10`; RESEARCH §4 cites its sources and flags the 1952 squid-axon speeds as unconfirmed); fluid and generative pre-flight across extreme cars (`DGM11`, `DGM15`: the tree is fraction-based, so 4,500 and 12,000+ rpm cars change only the thresholds); no readout digit flashing above 3 Hz at the limiter (speed held by `Hysteresis`); goldens on lavapipe in WSL (`DGM13`).
- **Family spec (FUI dialect):** a three-term neon light (core, 6 px halo, 24 px bloom at 0.12) on the front, boutons and gear only; no glow on ranks 4 and 5; magenta `accent` for the shift and limiter only; labels in Chakra Petch; the screen as a three-state machine; glitch only as an event, never on the gear.
- **Category Sci-Fi, "A render must show":** a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance.
- **Real geometry and maths row:** a travelling Nagumo front v(x, t) = 1 ÷ (1 + exp((x − ct) ÷ √(2D))), c = √(D ÷ 2)(1 − 2a), and Rall's law d_parent^(3/2) = Σ d_daughter^(3/2). Tests assert c = 0.35355 for D = 1, a = 0.25 and a symmetric branch at 0.6300 of its parent.
- **Flash and telemetry:** only the bouton strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode); the soma membrane at the limiter is steady. rpm, gear, speed, throttle, brake, steer and lateral G are verified; `clutch`, `torque`, `tyre_temp` and `cylinders` are decoded, not verified: confirm at check C or hide the part.
- **Brief's Risk line:** organic branching can read as noise at 220 mph. Keep the tree strictly symmetric with fixed levels, the 16 boutons a straight 30 px strip, and fibres beyond the front at alpha 22. Cost: 31 fibres and 16 pods as SDF capsules plus three 512-point polylines, about 0.15 ms, bloom on the front, boutons and gear only.
- **Pre-research correction:** the brief's 10 → 2 px taper breaks Rall's law; use 12.70 → 2.00 px (or 10 → 1.575 px).

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the Sci-Fi category or family:** none recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md).
- **On concept dashes,** 2026-11-28: "it doesnt need a real car target take inspiration from my catagories" and "each chat though should first web search" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Target").
- **On customising,** 2026-11-28 10:55: "you can change for example needle color etc" (recorded as TJS in [RESEARCH.md](RESEARCH.md) §9, item 8).
- **On every dash:** 2026-11-27, on the Liquid Glass pilot's direction: "exactly we want 2027 future not anything less just modern in all fairness"; 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (both tjx-verdicts.md); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- The v1 dash: a hardcoded "7" in the soma and a flashing "lightning" limiter (both replaced by the brief).
- A procedural-only "straight factory" look and ornamental glow ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), "Rejected" and "What separates the two").
- The family's "Is not" list: a flat framed rectangle, rainbow bargraphs, cyan, magenta and yellow at equal weight everywhere. RESEARCH §9 also rejects the benchmark's heat-map colours and Brainbow's many hues: amplitude is the luminance of `primary`, the plateau is `accent`, red is reserved.
- Saltatory node beads on the tree (that physics belongs to myelinated axons, RESEARCH §9 item 5) and a tree that reads as noise.
- The audit's findings across the concept dashes: the same skeleton (a gear lens, plain speed text, a row of beads, a wordmark), bare type on black, and, on `FaradayMandala`, a bright centre disc that carries no reading and trips the OLED's brightness limiter. The soma keeps a dark interior so the gear holds 7:1.
- A Sci-Fi sibling at thumbnail size (`EvaBioSync`, `ChronoEventHorizon`, `SolarisWarpCore`, `ArcLadderCascade`, `F35HelmetHmd`, `AeroPlasmaBlade`, `TeslaAdas`); the sibling check is still to do (step 1).
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a stylised apical tree (1 → 2 → 4 → 8 → 16) rising from a 260 px soma that holds the gear, with fibres glowing in one palette hue on black, the soma brightest, fibres tapering to hairline, as the benchmark's spike map reads.
- Signature moments: the depolarisation front climbs root-outward with rpm in the same frame and lands in the boutons from 75%, so tach and shift lights are one gesture ending above the gear; at the limiter the boutons strobe while the crown holds a steady accent plateau and the soma membrane thickens to 3 px (RESEARCH §7, B); on an upshift the front retreats with an after-hyperpolarisation dip and a 12-vesicle burst with a 250 ms lockout.
- Unit tests assert, without a GPU (RESEARCH §4): c = 0.35355 at a = 0.25, c = 0 at a = 0.5, c = −0.35355 at a = 0.75; the Rall ratio 0.62996; diameters from 12.70 px ending at 2.000 px (or from 10 px at 1.575 px); √d length ratios summing to 3.3205; v(√2) = 0.26894; e^(−400/255) = 0.208.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\neural_cyber_synapse\references\` with `SOURCES.md` (URLs only); `D:\FH6\dashes\neural_cyber_synapse\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Penpot page | `07 · NeuralCyberSynapse` in the master file | not created; no IDs recorded |
| Pre-build kit | [assets/clusters/neural_cyber_synapse/prebuild/](../../../../../assets/clusters/neural_cyber_synapse/prebuild/README.md), [manifest.json](../../../../../assets/clusters/neural_cyber_synapse/prebuild/manifest.json) | 1 item, `soma_membrane_grain` (4096² master only; the dash downsizes) |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/neural_cyber_synapse/` | none yet beyond `prebuild/` |
| Recipe | [neural_cyber_synapse.rs](../../../../../tools/asset-forge/src/recipes/neural_cyber_synapse.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\neural_cyber_synapse\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` lines 893 to 895 | the 3 pre-build files only |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/NeuralCyberSynapse_01_idle.png` to `_04_drift_braking.png`; copies in `D:\FH6\dashes\neural_cyber_synapse\renders\goldens-main\` | 4 files, drawing the scaffold |
| Renders, product page | `mockups/NeuralCyberSynapse/` (not in git); `D:\FH6\dashes\neural_cyber_synapse\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\neural_cyber_synapse\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-neural_cyber_synapse-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
