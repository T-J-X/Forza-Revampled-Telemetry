# ApertureNine: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then it reads [RESEARCH.md](RESEARCH.md) in full.

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `ApertureNine`, `aperture_nine` |
| Build # and catalog row | build #53, catalog row 34 |
| Category and shelf | Liquid Glass, shelf 7 of 8 (`catalog.rs`) |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`: no real car. `RESEARCH.md` names the benchmark: the nine-blade circular iris of the Canon RF15-35mm F2.8 L IS USM, seen through its front element |
| Views | cockpit only |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the shared scaffold |

## Who leads

Design Council hat **3B** by the phase 7 mapping of the Modern Digital family (root AGENTS.md gives 3B `Gt7HoodPro`, the family's pattern-setter: a frameless swept tach and a central gear pod). Because the category is Liquid Glass, the lens element in front of the blades follows the optics that root AGENTS.md assigns to 3A (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`). 3B owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (the `LiquidGlass` lenses above all) and this dash's references before Penpot, and run the reuse gate.
- DESIGN_BAR §4: the 15-pill crown fills outside-in on the exact threshold frame; the 300° ring and the housing stay at or under 0.20 relative luminance when static.
- DESIGN_BAR §5: verify the iris and optics constants against primary sources (`DGM10`); the gear stays inside r 128 at cap 200 with any font (`DGM14`); goldens on lavapipe in WSL only.
- The glass rule (CATALOG "Glass, and the two glass categories"): the front element is clear optical glass through `fh6_kit::OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band.
- Category note: the iris is seen through glass; lens elements sit in front of the blades and refract them; the blades stay black metal.
- Category line ("A render must show"): clear glass that reads by how it bends and catches light.
- Family spec: frameless; the scale maps to the car's shift rpm; one contrast hue; red never for structure; the "Apex lock" idea (fusion exactly at shift rpm) is what the tangency moment carries here.
- Target rule (`concept`): the Canon iris is the reference of the visual review.
- Maths row: nine discs of radius R_b with centres at distance e; inscribed radius R_b − e; stops = 2 log₂(r₁ ÷ r₂); exact circle only at e = 0, so with R_b = 200 the iris is round at idle.
- Brief Risk line: blades filled oledBlack, lit only by 1 px rims and a brushed lobe ≤ 18% luminance; aperture clamped at r ≥ 128; no overshoot; idle still.
- Pre-research corrections that win over the brief: "one perfect circle at shift" contradicts the maths row, so the proposed shift event is the nine flats touching an etched r 128 circle; the benchmark is the Canon RF15-35mm (the Leica Summilux-M 50 ASPH now has 11 blades); `snap`, not `ribbon`, gives "no overshoot".

## TJX's words

TJX has given no verdict on this dash itself (none in `tjx-verdicts.md`, `docs/PROGRESS.md` or the audit).

On the Liquid Glass category, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- 2026-11-27, on the `LiquidGlass` pilot direction: "exactly we want 2027 future not anything less just modern in all fairness".
- On the first Liquid Glass render (flat-faced pills and a disc with thin rims): "2027 future not anything less".
- On a murky single-slab Liquid Glass: "liquid ass".

On the Modern Digital family, recorded in tjx-verdicts.md:
- 2026-11-28, on the rebuilt `Gt7HoodPro` plate: "i like what you made"; on the lit LED run: "nrautiful"; where lit LEDs meet unlit lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- On the old `Gt7HoodPro` gear pod: "shit".

On every dash, recorded in tjx-verdicts.md and [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md):
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".
- 2026-11-28, on concept targets (CATALOG.md): "it doesnt need a real car target take inspiration from my catagories".
- 2026-11-28: "never ever dont we always make in penpot first then code ?".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- A murky or frosted front element, or flat-faced glass with painted rims (tjx-verdicts: "liquid ass", "2027 future not anything less").
- A hard straight-bladed polygon (reference photo 8, the five-blade pentagon, is the look to avoid).
- Nine black blades sweeping the periphery and competing with the gear (brief Risk line; RESEARCH.md §9 item 2 on the 300° spin).
- A scalloped nine-lobed edge from blade tips (option B of RESEARCH.md §4.4), which reads like `VisionPetals`.
- What the audit found on the Liquid Glass sibling `VernierLoupe`: glass that smears the scale under it, a speed in a bevelled rectangle, and an empty binnacle (`D:\FH6\audit\2026-12-01\findings.md`).
- The repeated concept skeleton the audit saw: a gear lens in the middle, speed as plain text on the right, beads above, a wordmark below (same file, "Seen across the concept dashes"). This brief also puts the gear in the centre and speed at +420, so the iris, ring and light-meter ladder must make the composition.
- A sibling: `VernierLoupe` (one lens on a rail), `SapphireMystery` (an invisible disc with floating hands), `LiquidGlass` (glass plates with travelling rim light), `VisionPetals` (overlapping clear discs). Tell: opaque black metal under one round lens, and a closing hole (RESEARCH.md §9 item 8).
- No review or audit findings exist for this dash yet.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment: at the shift rpm the nine flats touch the etched r 128 circle at once and the nine touch points light in steady `shift` (or the form the board picks); only the 15-pill crown strobes; on an upshift the iris re-opens on `snap` with a 1-frame rim flash (dropped in reduced flash).
- The front element refracts the blades (about ×1.1 to ×1.2 through `Profile::magnifier`); the gear is drawn above the glass, undistorted.
- Unit tests assert, without a GPU: inscribed(R_b, e) = R_b − e; corner(200, 72) = 130.8203; max/min(200, 72) = 1.02203; a circle at e = 0; 2 log₂(200 ÷ 128) = 1.28771 and the area count 1.26657 (name which); the nine-disc intersection equals the per-sector blade opening; the aperture never drops below 128 for any rpm ≥ shift; e = 2 R_p sin(α ÷ 2).
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief | [spec.md](spec.md) (CATALOG wins) | copied by the code re-cut |
| Sources list | Google Drive `aperture_nine\references\SOURCES.md` (15 entries) | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | `D:\FH6\dashes\aperture_nine\research\` | none yet (only copies of `README.md`, `RESEARCH.md`, `spec.md`) |
| Pre-build kit | `assets/clusters/aperture_nine/prebuild/` (`manifest.json`, `README.md`, `sheet.png`); the `brushed_black_titanium_blade` swatch is a 4096² master | on `main` |
| Penpot page | `07 · ApertureNine` | none yet |
| Board exports | `D:\FH6\dashes\aperture_nine\boards\` | empty |
| 4K masters | `D:\FH6\dashes\aperture_nine\masters\` (Google Drive is the fallback) | empty |
| Runtime assets | `assets/clusters/aperture_nine/` | only `prebuild/` |
| Recipe | [aperture_nine.rs](../../../../../tools/asset-forge/src/recipes/aperture_nine.rs) | empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | three rows, all for `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Optics it needs | [optics.md](../../../../../docs/specs/optics.md) §4 (contact magnifier), §7 (studio and light), §9 (thin film and multilayer stacks) | on `main` |
| Scaffold bench | [docs/perf/render-kit.md](../../../../../docs/perf/render-kit.md) | a live bench row "Aperture Nine" (CPU per frame 0.623 / 0.783 ms p50 / p99) taken while the module was the scaffold |
| Goldens | `tests/golden/images/ApertureNine_0{1..4}_*.png` | 4 files, of the scaffold frame |
| Golden copies | `D:\FH6\dashes\aperture_nine\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | `mockups/ApertureNine/`, then `D:\FH6\dashes\aperture_nine\renders\` | none yet |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
