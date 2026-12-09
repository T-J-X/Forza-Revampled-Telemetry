# AeroPlasmaBlade: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `AeroPlasmaBlade`, `aero_plasma_blade` |
| Build # and catalog row | build #55, catalog row 25 (a rebuild) |
| Category and shelf | Sci-Fi, shelf 7 of 8 (`catalog.rs`) |
| Family | Sci-Fi (FUI / film dialect), spec [sci-fi.md](../../../../../docs/design/families/sci-fi.md) |
| Target | `concept`: no real car. `RESEARCH.md` names the benchmark: the ONERA water-tunnel photograph (1974) of leading-edge vortices over a slender delta wing; the edge glow is measured against DBD plasma-actuator photographs |
| Views | hood only (anchor (1920, 1760), envelope 1760×400); no cockpit view |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (sci-fi, retro, synthwave and abstract). Root AGENTS.md gives 3C `RetroCyber` and `SynthwaveOutrun` with a VFD mandate; this dash is the family's FUI / film dialect instead (hairline structure, the three-term neon light, glitch only as an event). 3C owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (the `Gt7HoodPro` hood goldens above all, for daylight legibility) and the vortex references before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the 16-pod crown strip follows real shift-light logic on the exact threshold frame; rims, spars and 1000-rpm ticks stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: the hood envelope (400 px tall; the planform leaves 30 px a side and 20 px in height), `1000+ HP` and square emblems (`AHP11`); daylight white-bonnet contrast (`optical-oled-physics-audit`); constants from primary sources (`DGM10`); gear `10` fits the fuselage (`DGM14`); goldens on lavapipe in WSL only.
- Family spec (FUI dialect): hairline structure, a three-term neon light (core, 6 px halo, 24 px bloom at 0.12), glitch only as an 80 to 120 ms event and never on the gear; no glow on ranks 4 and 5; no flat framed rectangle.
- Category line ("A render must show"): a piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance.
- Target rule (`concept`): The ONERA water-tunnel photograph is the reference of the visual review.
- Maths row: Polhamus vortex lift C_L = K_p sin α cos²α + K_v cos α sin²α; the wound dye line r = √(Γt ÷ (2πθ)); sweep 55° gives AR 2.801; the Lamb-Oseen speed peaks at r = 1.1209 √(4νt).
- Brief Risk line: the gear stays on X 1920; the skin is never filled; the discharge steps are discrete; 1000-rpm ticks on each edge; bloom only on the discharge, gear and strip; about 0.1 ms.
- Pre-research corrections that win over the brief: a top-down 55° delta cannot fit 1700 × 380 (the box gives a 24.1° sweep), so the fix is the 55° delta seen from 18.24° above; the lituus is "a dye line released along a radius"; K_p 2.81 and K_v 3.33 are estimates until Polhamus Figs 6 and 9 are read.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit), and none on the Sci-Fi family's pattern-setter in `tjx-verdicts.md`.

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- On the old `Gt7HoodPro` (cyan swept wing ribbons, a glass gear pod, diamond lights): "shit"; "the two befores are so bad".
- 2026-11-28, on concept targets: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- The old `Gt7HoodPro`: cyan swept wing ribbons over the hood (tjx-verdicts, "Rejected"). A wide neon arrowhead on the hood is close to that; the delta must read as an aerodynamic object with vortices, not as ornamental ribbons.
- Decoration: a wide planform that reads as ornament, or a diagonal tach slower to read than an arc (brief Risk line).
- Procedural-only (tjx-verdicts, "Early previews"): PREBUILD lists no kit, but the cluster prompt asks for a bespoke ComfyUI and a bespoke Blender asset, visibly used (RESEARCH.md §8).
- What the audit found on the family pattern-setter `RetroCyber`: over the GPU limit (p50 0.506 ms), unlit segments as near-invisible smudges, a leftover-looking block (`D:\FH6\audit\2026-12-01\findings.md`).
- A flickering edge: streamers live for nanoseconds, so any visible flicker on the discharge is invented; draw it steady (RESEARCH.md §3).
- A sibling: `AeroSmokeTunnel` (Psychedelic) also swings smoke streamlines to β with dashes advected by distance; keep ours rank 4 and short, over the chord only, with the spirals and discharge carrying the identity. `SolarisWarpCore` (two columns, coil hoops), `NeuralCyberSynapse` (one branching tree), `ArcLadderCascade` (a horseshoe of spark gaps), `F35HelmetHmd` (HUD symbology; take only its stroke weights). Tell: a glowing V across the hood (RESEARCH.md §9 item 8).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: rpm lights the discharge from the apex to the tips in 20 discrete steps per side; at the shift rpm steady vortex spirals (the regularised lituus) leave the trailing edge near each tip in the shift colour while only the crown strip strobes; in a slide the nine streamlines swing to β and peel off the leeward tip as dashed separated flow.
- Gear change: the discharge falls back (or re-strikes from the apex) to the new rpm; the apex chevron's 1-frame rim flash becomes a 150 ms ease in reduced flash.
- Unit tests assert, without a GPU: AR = 4 ÷ tan 55° = 2.80083; r_max = 1.120906 √(4νt) (Γ = 1, ν = 1, t = 1 gives 2.241813 and v_max 0.0507842); the lituus at Γ = 2π, t = 1: r = 1.00000, 0.56419, 0.39894, 0.28209 at θ = 1, π, 2π, 4π; the regularised θ(0) = Γ ÷ (8πν); the 18.24° view's foreshortening 0.3130; C_L values of RESEARCH.md §4.1 once K_p and K_v are confirmed.
- Hood view only, inside the 1760×400 envelope, including the bloom and the tip spirals.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | `D:\FH6\dashes\aero_plasma_blade\research\references\SOURCES.md` (also Google Drive `aero_plasma_blade\references\`) | on the FH6 drive |
| Reference photos | `D:\FH6\dashes\aero_plasma_blade\research\references\` | five images (refs 03, 05, 06, 07, 12) and `FETCHED.md`, the fetch log of 2026-11-28 |
| Pre-build kit | none (PREBUILD.md: procedural only by its brief) | none |
| Penpot page | `07 · AeroPlasmaBlade` | none yet |
| Board exports | `D:\FH6\dashes\aero_plasma_blade\boards\` | empty |
| 4K masters | `D:\FH6\dashes\aero_plasma_blade\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/aero_plasma_blade/` | does not exist yet |
| Recipe | [aero_plasma_blade.rs](../../../../../tools/asset-forge/src/recipes/aero_plasma_blade.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/AeroPlasmaBlade_hood_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\aero_plasma_blade\renders\goldens-main\` | the scaffold goldens from `main` |
| Review renders | `mockups/AeroPlasmaBlade/`, then `D:\FH6\dashes\aero_plasma_blade\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Sci-Fi follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
