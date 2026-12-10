# SolarisWarpCore: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `SolarisWarpCore` (`solaris_warp_core`), `ClusterTheme::SolarisWarpCore` |
| Build # and catalog row | build #46, catalog row 24 (a rebuild: the v1 module is at commit `21e8a06`, `crates/fh6-clusters/src/legacy/solaris_warp_core.rs`) |
| Category and shelf | Sci-Fi, shelf 4 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Sci-Fi, FUI / film dialect, spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md); pattern-setter `RetroCyber` |
| Target | `concept`: no real car. [RESEARCH.md](RESEARCH.md) §1 names the benchmark: the Gas Dynamic Trap at the Budker Institute, Novosibirsk, a long straight axisymmetric magnetic mirror (JET and W7-X stay as mood references for the coil hall) |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3C** (sci-fi, retro, synthwave and abstract; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3C mandate is written for the VFD dialect (`RetroCyber`, `SynthwaveOutrun`); this dash belongs to the family's other dialect, FUI and film hardware, and takes from 3C the ownership of the Penpot page, the signature moments and the design part of the closing review.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1 (`RetroCyber` is this family's), the Drive `solaris_warp_core\references\` folder and the reuse gate before Penpot.
- **DESIGN_BAR §4**: the 12-pod strip fills outside-in and is the only part that strobes; the arc bridge is steady; coil hoops and every static rim at or under 0.20 luminance; tyre cells without glow.
- **DESIGN_BAR §5**: KPR9 raw-material prompts for the plasma striations (never "gauge"); AHP11 envelope; AHP12 macro crops of a coil hoop and the arc ends; OOP9 parked GPU cost (the parked car is still by rule); DGM10 the plasma constants from Fitzpatrick, Haines and the Balmer data; DGM11 diesels with high boost, NA cars that never pinch, EVs; DGM15 pre-flight charts; DGM13 lavapipe goldens.
- **Family spec, FUI dialect**: hairline structure, procedural geometry, a three-term neon light (core, 6 px halo, 24 px bloom at 0.12), glitch only as an event and never on the hero gear, Chakra Petch labels, no glow on ranks 4 and 5; signature sector boot within 1 s and skippable, gear and speed live from frame 1.
- **Sci-Fi category, "A render must show"**: "A piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance."
- **Maths row** (CATALOG, "Real geometry and maths"): trapped fraction √(1 − 1 ÷ R_m); Bennett μ₀I² = 8πN k_B(T_e + T_i); the column radius goes as I^(−3/2) under adiabatic compression; the fallback is this model at a lower resolution, not curl noise. Tests assert mirror ratio 4: loss-cone half-angle 30.00°, trapped fraction 0.8660.
- **Pre-research corrections** (the brief's "Checked by pre-research" line, which wins): I^(−3/2) holds for γ = 5/3 (I^(−1) at γ = 2) and Z = 1; the curl-noise fallback conflicts with the maths row; circular hoops, not D-shaped; end coils carry about 8.4 times the current for R_m = 4; the white core is palette, since hot plasma's core is dark in visible light; benchmark the Gas Dynamic Trap.
- **Idle is still** (brief's Risk line, RESEARCH.md §3 motion rule): the plasma noise advances only by distance and boost, never by the clock.
- **Flash and telemetry** (CATALOG): only the strip strobes, 10 Hz at 50% duty, a 2 Hz breath in gentle mode; the arc never flickers; tyre temperature, fuel, torque and distance are decoded, offset confirmed at check C; models say `MODEL`.
- **Risk line** (brief): column plasma peaks at 70% luminance while the gear is 100% ink on a dimming pad; two 90 × 380 noise columns plus bloom about 0.12 ms; the arc is a single SDF capsule.

## TJX's words

TJX has given no verdict on this dash itself, and [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) holds none on the Sci-Fi family. On its target and the bar every dash meets:
- 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-27 (CLUSTER_PROMPT.md step 5, the bar for every direction check): "2027 future not anything less".
- 2026-11-23, on procedural-only previews (tjx-verdicts, "Rejected"): "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- **Procedural-only** hardware (rejected 2026-11-23, above): the coil hoops are rendered titanium hardware, the plasma dressing a ComfyUI texture over the model.
- **Family "Is not"**: a flat framed rectangle, always-on scanlines over off pixels, rainbow bargraphs, cyan, magenta and yellow at equal weight everywhere.
- **The audit's findings on the family pattern-setter `RetroCyber`** (2026-12-01): over the GPU limit (p50 0.506 ms against 0.5 ms); unlit segments as near-invisible smudges; a gear digit that breaks the family's colour set.
- **Clock-driven plasma** that moves at idle; **columns that out-shout the gear** (brief's risk).
- **A light sabre**: a palette core with no edge sheath (RESEARCH.md §4.4 recommends a faint brighter shoulder at the rim).
- **A tokamak**: D-shaped hoops belong to a torus; this is a straight mirror with circular hoops and a heavier end pair.
- **Curl noise drawing the figure**: noise only dresses the model's envelope.
- **A sibling**: `NeuralCyberSynapse` (one central organic tree), `TeslaAdas` (a road scene). The tell: two straight symmetric pillars with titanium hoops and an arch over the gear.
- **The v1 module**: a rebuild starts from this research and the brief, not from the v1 look.
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moments work from telemetry: plasma rises in both columns in step with rpm; boost pinches each filament from 40 to 22 px by a = 40 × (1 + 0.48968·boost⁺)^(−3/2); lateral G pushes the plasma up to 18 px toward one wall; at the shift rpm a steady 6 px arc in the shift colour bridges over the gear while only the strip strobes; on an upshift each coil the plasma drops through gives a one-frame 60% rim flash, top to bottom, within 50 ms; the boot energises the coils in pairs from the base in 5 steps; a parked car revving in neutral is still.
- The unit tests assert, without a GPU: R_m 4 gives 30.0000° and 0.866025; a(2I) ÷ a(I) = 0.35355 and T(2I) ÷ T(I) = 4 at γ = 5/3; end coils at 8.4009 times the central current give R_m 4.000 for ten loops of radius 45 px over 380 px (RESEARCH.md §4).
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\solaris_warp_core\references\` with `SOURCES.md` | 13 references listed in RESEARCH.md §2; no image bytes saved; no visible-light photo of GDT plasma found; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · SolarisWarpCore` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\solaris_warp_core\masters\` (Drive fallback) | empty |
| Pre-build kit | none (RESEARCH.md §8; [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) calls the coil hoops optional profile strips with the brief's analytic bevel as default) | `assets/clusters/solaris_warp_core/` does not exist |
| Recipe | [solaris_warp_core.rs](../../../../../tools/asset-forge/src/recipes/solaris_warp_core.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/SolarisWarpCore_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-solaris_warp_core-*` | none |
| Renders | `mockups/SolarisWarpCore/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\solaris_warp_core\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the four scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
