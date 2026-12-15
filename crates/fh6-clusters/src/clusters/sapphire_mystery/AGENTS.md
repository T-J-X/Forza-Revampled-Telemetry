# SapphireMystery: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md), [spec.md](spec.md) and [README.md](README.md).

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `SapphireMystery`, `sapphire_mystery` (`ClusterTheme::SapphireMystery`) |
| Build #, catalog row | build #35, catalog row 37 |
| Category, shelf | Liquid Glass, shelf 4 (`catalog.rs`); moved from Apple Vision on 2026-11-28 to make room for `CarplayIsland` |
| Family | Classic Analog, spec [classic-analog.md](../../../../../docs/design/families/classic-analog.md) |
| Target | `concept`: no real car. The idea comes from the brief and the category, and `RESEARCH.md` names one real benchmark: the Rotonde de Cartier Mysterious Hour (calibre 9981 MC), with the Cartier Model A mystery clock as the second reference. |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). No hood variant. |
| Pattern-setter | no (the family's is `PorscheAnalog`; the category's lead dash is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research, there is no `HANDOVER.md` |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source of these values. Only the dash chain edits that table.

## Who leads

Design Council hat **3B** by the family mapping (Classic Analog). Its glass is bound by the Liquid Glass rules that root `AGENTS.md` gives hat 3A: clear synthetic sapphire as a real optical object (`fh6_kit::OpticalGlass`, exact Fresnel, Snell and Beer-Lambert), never a frosted or tinted panel, a painted rim or a texture inside the glass. The 3B director owns the board and the signature moments; the glass follows 3A's physics.

## Rules that bind it

- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens (`LiquidGlass` first, for the optics) and the Drive `sapphire_mystery\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4:** only the 13 floating dots strobe; the 12 o'clock index and the disc rim light steady. The lume indices are static parts at idle: `visual-review static` must keep unchanged pixels at or below 0.20 relative luminance.
- **DESIGN_BAR §5:** `OOP` checks on linear luminance (dim lume by its light, never by alpha); clear optical glass (`OOP`); goldens on lavapipe in WSL (`DGM13`); primary-source optical constants (`DGM10`; the sapphire indices in RESEARCH §4.1 are cited from refractiveindex.info's 1972 Sellmeier fit).
- **The glass rule** ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Glass, and the two glass categories"; [optics.md](../../../../../docs/specs/optics.md)): the invisible disc and the cabochon are clear `OpticalGlass`; no frost, no flat tint, no painted rim, no fresnel band. The brief's "alpha 28" and "alpha 44" become physics (an uncoated disc dims the game by about 9 of 255).
- **Category Liquid Glass, "A render must show":** clear glass that reads by how it bends and catches light. The category note: the invisible disc and the domed cabochon are the instrument; hands, lume and indices stay Classic Analog; no frost and no light running round the rims, so it is never mistaken for `LiquidGlass`.
- **Family spec:** `needle` spring T 0.07, ζ 0.75 with feed-forward; first-start sweep 350 ms up and 300 ms down; static surfaces at or below 20% luminance. Its "fresnel to 40/255, crescent 18/255, AR rim `#7B6CFF`" line is out of date: optics.md §11 replaced it (the MgF₂ coat colour is `#9E51FF`), RESEARCH §9 item 7.
- **Real geometry and maths row:** a domed contact lens (optics.md §4) and first-order lume decay. Tests assert q is 1 ÷ e after τ, and two half steps equal one whole step to a relative 1e-6 (exact equality fails in f32: bit-equal only 24.6% of the time, RESEARCH §4.5). "A hemisphere magnifies by n" holds at the centre only (1.7682 ordinary, 1.7601 extraordinary).
- **Flash and telemetry:** only the dot strip strobes (10 Hz at 50% duty; 2 Hz breath in gentle mode). Every field the dash reads is verified (rpm, gear, speed, lateral and longitudinal G); `OemDashOpaquePct` is config.
- **Brief's Risk line:** with no face or ring the dial can lose its frame over a busy scene at 0% scrim: keep the quarter numerals and the dimming pad, cap the wake at three lit indices behind the hand, and pass the blur gate on a C1 capture (gear at least 7:1, speed at least 4.5:1). Estimated cost 0.15 to 0.2 ms, with dither against banding.

## TJX's words

- **On this dash:** none recorded. TJX's verdicts page does not name it, and it has had no thread.
- **On the Liquid Glass category and family,** from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): on a murky single-slab Liquid Glass, "liquid ass"; on the first Liquid Glass render, "2027 future not anything less"; on the Liquid Glass pilot's direction (2026-11-27), "exactly we want 2027 future not anything less just modern in all fairness".
- **On its family (Classic Analog), its pattern-setter `PorscheAnalog`,** 2026-12-01: "amater hour" (`D:\FH6\audit\2026-12-01\findings.md`).
- **On customising,** 2026-11-28 10:55: "you can change for example needle color etc" (recorded as the owner's words in [RESEARCH.md](RESEARCH.md) §5).
- **On every dash:** 2026-11-23: "force it to use blender and comfyui, we want the best not subpar" (tjx-verdicts.md); 2026-11-28: "never ever dont we always make in penpot first then code ?" (CLUSTER_PROMPT.md); 2026-12-01: "Seriously make sure all threads are correct alot of work looks like shit" (`D:\FH6\audit\2026-12-01\findings.md`).

## What it must never look like

- The rejected murky single slab ("liquid ass") and the flat-faced glass pills of the first Liquid Glass render ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).
- `LiquidGlass`: no frost, no light running round the rims, no upshift ripple through the dome (that is `LiquidGlass`'s gear change; RESEARCH §7).
- The audit's findings on the concept glass dashes: `VisionPetals` petals that read as flat blue discs and turn muddy where they overlap; `VernierLoupe` speed in a bevelled rectangle and a loupe that smears what it should magnify; across the concept dashes, the same skeleton (a gear lens in the middle, plain speed text, a row of beads, a wordmark) and bare type on black with no instrument round it.
- A hemisphere over a cap-190 gear (RESEARCH §4.2 shows it bent badly beyond 0.375 R) and a double image from birefringence (at most 0.20 px, so the dash draws one image).
- Audit 2026-12-01: no section for this dash.

## Done means

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a mystery dial the Rotonde's owner would recognise: a lance floating over the live cockpit with its root lost in an invisible Ø520 disc that shows only as a key-light crescent, lume indices on three parallax layers, the gear in a clear domed cabochon.
- Signature moments: the lume wake (each index charged as the hand passes, τ 400 ms, tapered 1, 0.66, 0.33 behind the tip, idle still with only the bracketing pair lit); at the limiter the disc shows itself by light (RESEARCH §7, A: a horizon-ring environment lights its whole rim steady) while only the dots strobe; on a gear change the cabochon refocuses (power 1.15 → 1.0 → 1.15 over 180 ms).
- Unit tests assert, without a GPU: the maths row (q = 1 ÷ e after τ; two half steps against one whole step to 1e-6), per-frame decay 0.95919 at 60 fps and 0.97938 at 120 fps, q = 0.5 after 277 ms, `Profile::magnifier(115, n, n)` giving the hemisphere with centre magnification n within 0.5%, and no division by zero across 48 indices when `max_rpm` is 0.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28; step 1 not done |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\sapphire_mystery\references\` with `SOURCES.md` (URLs only); `D:\FH6\dashes\sapphire_mystery\research\` | Drive not mounted on 2026-12-01, so unverified; the D: folder holds copies of `RESEARCH.md`, `README.md` and `spec.md` |
| Penpot page | `07 · SapphireMystery` in the master file | not created; no IDs recorded |
| Pre-build kit | none (PREBUILD.md: the cabochon is optical glass the kit computes) | none |
| Bespoke runtime assets and `ASSETS.md` | `assets/clusters/sapphire_mystery/` | folder does not exist |
| Recipe | [sapphire_mystery.rs](../../../../../tools/asset-forge/src/recipes/sapphire_mystery.rs) | registered, empty (11 lines) |
| Masters | `D:\FH6\dashes\sapphire_mystery\masters\` (Google Drive is the fallback) | empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's) |
| Goldens | `tests/golden/images/SapphireMystery_01_idle.png` to `_04_drift_braking.png`; copies in `D:\FH6\dashes\sapphire_mystery\renders\goldens-main\` | 4 files, drawing the scaffold |
| Renders, product page | `mockups/SapphireMystery/` (not in git); `D:\FH6\dashes\sapphire_mystery\renders\` | no dash render yet |
| Boards | `D:\FH6\dashes\sapphire_mystery\boards\` | empty |
| Handover shots | `docs/handover-shots/cluster-sapphire_mystery-*.png` | none |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
