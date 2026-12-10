# KaleidoscopeMirror: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `KaleidoscopeMirror`, `kaleidoscope_mirror` |
| Build # and catalog row | build #51, catalog row 66 |
| Category and shelf | Abstract, shelf 5 of 9 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`: no real car. `RESEARCH.md` names the benchmark: the C. G. Bush parlour kaleidoscope (1874, The Henry Ford) |
| Views | cockpit only |
| Pattern-setter | no |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3C** (the phase 7 mapping puts the Fluid / Generative family with sci-fi, retro, synthwave and abstract). Root AGENTS.md names 3C for `RetroCyber` and `SynthwaveOutrun` with a VFD mandate that does not apply to this look. For this dash 3C owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the ten lamps fill outside-in on the exact threshold frame; the arc and eyepiece ring stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: verify R and the pendulum constants against primary sources (`DGM10`); pre-flight charts (`DGM15`); sibling check (`DGM11`); goldens on lavapipe in WSL only (`DGM13`); gear `10` and the 20-copy figure fit (`DGM14`).
- Family spec: physics under the readouts, still at idle, never crossing the gear glyph; near-white under 15% of lit pixels.
- Target rule (`concept`): the Bush kaleidoscope is the reference of the visual review.
- Category line ("A render must show"): one abstract figure that is an exact formula of what the car is doing, calm at steady input, alive when driven, clean on black; no texture draws it.
- Category note: the figure follows its maths row, and the colour law applies.
- Maths row: two first-surface mirrors at 180° ÷ n, dihedral group D_n of order 2n; a copy that met k mirrors keeps R^k, R = 0.92; a chip of length L swings at √(g_eff ÷ L) ÷ 2π with g_eff = √(g² + |a|²), |a| limited to 1 g, and hangs at atan(a_lat ÷ g).
- Colour law: hue varies only on the rank-4 figure; chip colours are absorptions from the palette's primary, secondary and accent; lamps, arc, gear and speed stay on palette roles; red stays reserved.
- Baked assets dress the chips and the eyepiece; they never draw the figure.
- Brief Risk line: no chip brighter than 35% of the gear; true-black Ø190 core; gear and lamps pass the blur gate with the figure at full light; no chip above 1 Hz; the change of mirrors is a fade or a hinge, never a cut; at most 20 copies of eight chips.
- Pre-research corrections that win over the brief: chips run 0.36 m to 1 m (the module's `spec.md` still says 0.25 m and is stale); R = 0.92 is a normal-incidence value, about 0.86 at grazing incidence.

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On its category and target, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md):
- 2026-11-28, adding the Abstract category: "eight brand-new dashes on top of these".
- 2026-11-28, on the Psychedelic and Abstract dashes: "the fluid ones i want real geomatry and maths going on"; they "will be insane", with "very complex geomatry on some".
- 2026-11-28, on concept targets: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A screensaver: a figure that turns or swings at idle (family "Is not"; chips hang still at |a| ≈ 0).
- A figure that flickers: any chip above 1 Hz, or a hard cut between gears (brief Risk line).
- Procedural-only (tjx-verdicts, "Early previews": "straight factory"): the cut-glass chips and the knurled eyepiece must read as rendered glass and metal.
- A figure that outshines the gear (brief Risk line, 35% cap).
- The repeated concept skeleton the audit saw: a gear lens in the middle, speed as plain text on the right, beads above, a wordmark below, with large empty black areas (`D:\FH6\audit\2026-12-01\findings.md`, "Seen across the concept dashes"). This brief also centres the gear in a figure with speed to the right, so the eyepiece, the arc and the felt-force number must carry the composition.
- A sibling: `VisionPetals` (a rosette of glass circles), `LorenzButterfly` (one open 3D curve), `HarmonographDrive` (one damped ink line), `HyperbolicTiles` (tiling to the rim). The tell is mirror copies of loose chips with straight seams, 2n points (RESEARCH.md §9 item 11).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: on every gear change the mirrors turn from 180° ÷ n to 180° ÷ (n ± 1), by the 150 ms fade or the recommended 250 ms hinge, and the figure gains or loses two sectors; in a corner the chips fan open, short ones first, and settle.
- Limiter: only the ten lamps strobe; the arc holds a steady `shift`.
- Unit tests assert, without a GPU: 2n copies for n = 1 to 10 with exactly one copy at k = n; darkest copy 0.92^10 = 0.434; 0.831 Hz and 0.498 Hz at rest for 0.36 m and 1 m; 0.988 Hz at 1 g for 0.36 m; no chip above 1 Hz for any clamped |a|; hang 45.00° at 1 g to the outside of the corner; arm 0.707 L at 1 g longitudinal (RESEARCH.md §4.5).
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins; stale on chip lengths) | copied by the code re-cut |
| Sources list | Google Drive `kaleidoscope_mirror\references\SOURCES.md` | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\kaleidoscope_mirror\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | `assets/clusters/kaleidoscope_mirror/prebuild/` (`manifest.json`, `sheet.png`, `sprites/eyepiece_ring_380_{0,1,2}.png`) | on `main` |
| Penpot page | `07 · KaleidoscopeMirror` | none yet |
| Board exports | `D:\FH6\dashes\kaleidoscope_mirror\boards\` | empty |
| 4K masters | `D:\FH6\dashes\kaleidoscope_mirror\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/kaleidoscope_mirror/` | only `prebuild/` |
| Recipe | [kaleidoscope_mirror.rs](../../../../../tools/asset-forge/src/recipes/kaleidoscope_mirror.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | six rows, all for `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/KaleidoscopeMirror_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\kaleidoscope_mirror\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/KaleidoscopeMirror/`, then `D:\FH6\dashes\kaleidoscope_mirror\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Abstract follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
