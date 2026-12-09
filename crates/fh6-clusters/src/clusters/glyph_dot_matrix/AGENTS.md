# GlyphDotMatrix: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `GlyphDotMatrix` (`glyph_dot_matrix`), display name "Glyph Dot Matrix" |
| Build # and catalog row | build #21, catalog row 6 (a rebuild of the v1 dash) |
| Category and shelf | Retro, shelf 5 |
| Family | Modern Digital 2027 ([modern-digital.md](../../../../../docs/design/families/modern-digital.md)) |
| Target | `concept`: no real car. RESEARCH.md names the Nothing Phone (3) Glyph Matrix as the benchmark for the dot optics, and the 1980s LED dot-matrix display (HP HDSP-2000 family, 5 × 7 and 8 × 8 modules, scoreboards) as the period hardware it is faithful to |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `Gt7HoodPro`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3B (by the phase 7 mapping for the Modern Digital 2027 family, whose pattern-setter `Gt7HoodPro` 3B owns). Root AGENTS.md's 3B section names `Gt7HoodPro`'s frameless clean language. The Retro category's period-hardware realism also binds this dash (rule below), so 3B leads with the Retro rule beside the family spec.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`Gt7HoodPro` for the family, `RetroCyber` for the Retro neighbour) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §3, Retro rule: realistic period LED dot-matrix hardware (dark ceramic or epoxy face, domed wells, a tilted contrast filter, lit dots with a hot core and soft halo), never stylised UI; OSD `config.extra` keys for the display colour and the filter, listed in `spec.md`, `mod.rs` and `HANDOVER.md` (RESEARCH.md §1.4 proposes `GlyphDotMatrixFilter`, `GlyphDotMatrixLouvre`, `GlyphDotMatrixGhost`, `GlyphDotMatrixDot`); there is no needle and no printed dial face, so those keys do not apply; gear, speed and shift dots stay readable in every choice.
- DESIGN_BAR §4: only the super-dot row strobes; the dyno shift hint (dots beyond the learned peak at 60%) is steady; digits hold by hysteresis; unlit wells and labels stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet every asset at 1:1; check the envelope (the 1,152 px bar fits 1,440), 4-digit power and a square emblem; goldens on lavapipe in WSL only.
- Family spec (Modern Digital 2027): frameless; the gear the largest glyph; red only for limits; every scale mapped to the car's shift rpm; no SimHub template look.
- Target `concept`: the benchmark is named in RESEARCH.md §1; the dash borrows the scoreboard grammar, not any car's layout.
- Category Retro, "A render must show": "One named instrument or display technology of its era, drawn as that technology really looks: realistic old-school meters faithful to the real period hardware, never stylised UI". The Retro wish in CATALOG.md says the concept dashes in this category, this one included, keep their idea but draw it as a real period technology would show it.
- Real geometry and maths: no row. The unit tests still assert the derived torque and the dyno binning (RESEARCH.md §4).
- Brief's Risk line: v1 failed on rank inversion (rings and a canvas-wide grid dominated, the gear was tiny), and dense dot fields can moiré on the WRGB subpixels; gear dots at least 24 px and the only bloom; dyno at or under 30% luminance with no glow; even-pixel pitches with fwidth antialiasing; no grid outside cells; about 1,500 instanced dots in one draw, est. 0.05 ms; fixed dyno arrays.
- Pre-research correction: PREBUILD.md lists this dash as procedural only, but the asset rules require bespoke ComfyUI and Blender assets.

## TJX's words

On this dash: none yet. `tjx-verdicts.md` does not name it, and no thread exists.

On its category (Retro wish, CATALOG.md, 2026-11-28 10:53 and 10:55):
- "Yes these old school ones that look realistic is what I'm looking for", "Retro".
- "Yes and you can change for example needle color etc".

On its target type, 2026-11-28: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search" (CATALOG.md, "Target").

On its family's pattern-setter `Gt7HoodPro` (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- The rebuilt plate, 2026-11-28: "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad".
- The old `Gt7HoodPro`: "shit".

On every dash: "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27), and on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar" (2026-11-23).

## What it must never look like

- The v1 dash: rings and a canvas-wide dot grid dominating a tiny gear, PCB traces, registration crosses, perimeter glyph strips and "OP-1" readout modules.
- A full-field dot grid: unlit dots exist only inside glyph cells and bar tracks.
- A flat or stylised dot UI that only hints at the period (Retro wish), or flat SDF discs with no lens, well or filter.
- `RetroCyber` (VFD segments, cyan phosphor, filter glass) or `SynthwaveOutrun` at thumbnail size.
- A copy of the phone: no Nothing marks, no Ndot face (the glyphs are original 5 × 7 bitmaps), and no big 25 × 25 disc.
- Grey beads for unlit shift lights (audit, "Seen across the concept dashes": "Unlit shift lights are grey beads that carry no form of their own"). The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moment, the self-drawing dyno: at throttle ≥ 0.95 each of 64 rpm bins keeps the highest power (filled dots) and torque (hollow ring dots), so the car's wide-open-throttle curve draws itself in the first pulls; a 2 × 2 operating point rides it; the learned peak gets a 3-dot crown; past it the bar dots beyond dim to 60%. The gear change re-rasters top to bottom in 50 ms with the new value present from frame 1. Only the super-dot row strobes.
- Unit tests, without a GPU: τ = P × 60 ÷ (2π × rpm), 300 kW at 6,000 rpm gives 477.5 N·m, with no sample below 300 rpm; bin widths 112.5 rpm (800 to 8,000) and 171.9 rpm (1,000 to 12,000); a sweep at 15,000 rpm/s over 800 to 8,000 leaves no empty bin; both 64-bin arrays reset when the car ordinal changes; the gear cell 150 × 210 px and the speed 272 px wide.
- Recognisable parts: round dots in real wells behind a filter, 5 × 7 character cells, a scoreboard dot bar.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins |
| Sources | Drive `glyph_dot_matrix\references\SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted); RESEARCH.md says refs 1 to 5 were saved there |
| Reference photos | `D:\FH6\dashes\glyph_dot_matrix\references\` | none on D: |
| Penpot page | `07 · GlyphDotMatrix` | none recorded; step 1 looks for a page from before 2026-11-27 |
| Masters | `D:\FH6\dashes\glyph_dot_matrix\masters\` | `prebuild-worktree\` (a prebuild sheet, `computed\contrast_filter_tints_master.png`, `computed\led_dot_halo_{amber,clear,neutral,red}_master.png`, `swatches\smoked_filter_substrate\`), not on `main`; no bespoke master yet |
| Runtime assets | `assets/clusters/glyph_dot_matrix/` | none (folder does not exist on `main`) |
| Recipe | [glyph_dot_matrix.rs](../../../../../tools/asset-forge/src/recipes/glyph_dot_matrix.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/GlyphDotMatrix_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/GlyphDotMatrix/` (local); `D:\FH6\dashes\glyph_dot_matrix\renders\` | `renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\glyph_dot_matrix\boards\` | empty |
| Research copies | `D:\FH6\dashes\glyph_dot_matrix\research\` | README.md, RESEARCH.md, spec.md |
| v1 code | `git show f1b3a3c:crates/fh6-clusters/src/clusters/glyph_dot_matrix.rs` (and `21e8a06:crates/fh6-clusters/src/legacy/glyph_dot_matrix.rs` per root AGENTS.md) | read only, to know what failed |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Retro follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
