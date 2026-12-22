# LumenEtch: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other work.

## Catalog row

| Field | Value |
|---|---|
| Dash, snake name | `LumenEtch`, `lumen_etch` (`ClusterTheme::LumenEtch`) |
| Build #, catalog row | 62, catalog row 30 |
| Category, shelf | Liquid Glass, shelf 6 of 8 |
| Family | Liquid Glass, spec [liquid-glass.md](../../../../../docs/design/families/liquid-glass.md); reference build `crates/fh6-clusters/src/clusters/liquid_glass/` |
| Target | `concept`: no real car; `RESEARCH.md` names the benchmark, the LED-base edge-lit engraved acrylic plaque (US patent 6,481,131) |
| Views | cockpit only |
| Pattern-setter | no (the Liquid Glass pattern-setter is `LiquidGlass`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold, `RESEARCH.md` is the pre-research note |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat **3A** (Liquid Glass; phase 7 [AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root `AGENTS.md` Agent 3A: every piece a real optical object computed by `fh6_kit::OpticalGlass` (Fresnel, Snell, Beer-Lambert), light living under the glass, thin rims from one studio; "never a frosted or tinted panel, a painted rim, sheen or fresnel band, or a texture inside the glass". This dash is one flat light guide: its glass shows only at its polished edges and through its etched light.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: the five goldens (`LiquidGlass` is the family's) and Drive `lumen_etch\references\` before Penpot; `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the top 17-dot strip strobes; the top-edge exit line is steady; the polished face edges are static and stay at or below 0.20 relative luminance.
- DESIGN_BAR §5: frost texture vetting at 1:1 (≤4% amplitude, no ghost numerals), envelope 1440×560, moiré on WRGB (etched lines ≥ 3 px), primary-source constants (PMMA index, DGM10), lavapipe goldens.
- The glass rule and [optics.md](../../../../../docs/specs/optics.md): clear optical glass, no frost, no flat tint, no painted rim, no fresnel band. Here the etch is the light source, not a tint over the glass; the slab between the etch stays clear (RESEARCH.md §9 item 2, for the lead to confirm). Any new optic (PMMA, the light-guide law) is added to optics.md, with its source, before use.
- Family spec `liquid-glass.md`: light lives under the glass; thin rims from one studio swinging with lateral G; "Is not" a slab with blobs, a frosted or tinted panel, a painted rim, a caustic wallpaper.
- Target `concept`: one benchmark (the edge-lit plaque); the thread searches the web first.
- Liquid Glass category, "A render must show": clear glass that reads by how it bends and catches light; no frost, no flat tint, no painted rim.
- "Real geometry and maths" row: an edge-lit light guide, θ_c = asin(1 ÷ n), dΦ/dh = −κ(h)Φ, B = κΦ; a uniform etch fades as e^(−h ÷ λ); an etch graded as κ = 1 ÷ (L − h) is evenly bright. θ_c = 42.16° for n = 1.49; with L = 500 the graded etch gives B = 0.002 everywhere.
- Pre-research corrections that win over the brief: B = Φ0/L (0.002 Φ0 per px); κ = 1/(L − h) diverges at the top edge and needs a cap; cast acrylic gives 42.14°; the board rules on "no frost" against etched frost, the slab against "no slab", and "procedural only" against the bespoke-asset rule.
- The Psychedelic/Abstract colour law does not apply.
- Brief's Risk line: the exponential falloff dims the top of the gear below the blur gate, and dense etched lines moiré on WRGB subpixels. A 70% floor inside ranks 1–2 (or the graded etch), etched lines ≥ 3 px with SDF AA, frost ≤ 4%, nothing lit outside the etch.

## TJX's words

On this dash: none recorded (no thread; tjx-verdicts names no verdict on it).

On its family and category, Liquid Glass ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- `LiquidGlass` pilot direction, 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- The first Liquid Glass render (flat-faced pills, thin rims): "2027 future not anything less".
- A murky single-slab Liquid Glass: "liquid ass".

On every concept dash (CATALOG.md, Target, 2026-11-28): "it doesnt need a real car target take inspiration from my catagories". On all work (`D:\FH6\audit\2026-12-01\findings.md`, the audit of 2026-12-01): "Seriously make sure all threads are correct alot of work looks like shit". On every dash (tjx-verdicts.md, early previews, 2026-11-23): "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- One murky slab ("liquid ass"): the slab is invisible except for its two 1 px polished face edges and its etched light; prove it at thumbnail size.
- Frost or tint over the whole glass, a painted rim, a caustic wallpaper, a texture inside the glass.
- A gear whose top falls under the blur gate (the uniform etch loses 30% across a 210 px glyph at λ 600).
- Moiré from dense etched lines on the WRGB panel.
- Fake physics passed off as real: throttle changing λ, the 50 ms fill and the 4000 px/s side glint are stylised and must be labelled so (RESEARCH.md §4.5, §4.6).
- Procedural only (the brief's "procedural only"; TJX, 2026-11-23, rejected procedural-only work).
- Its siblings (RESEARCH.md §9 item 9): `LiquidGlass` lenses and fuses drops; `VernierLoupe` magnifies; `SapphireMystery` hides a disc; `ApertureNine` shows an iris through lenses; `DichroicLouvre` colours by thin films; `FibreOpticCorona`, the closest, carries light in 96 fibres to bright tips. LumenEtch is one flat sheet with no lensing, lit only along its etch and its top edge. The catalog dropped `EdgeLitEngraving` and `EdgelitStrata` as "the same edge-lit slab as `LumenEtch`".
- The audit of 2026-12-01 has no section for this dash. Its "Seen across the concept dashes" lines apply as warnings: the repeated skeleton, bare type on black, large empty black areas, formless grey unlit lamps.

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain), "The auto-chain": `RESEARCH.md` and `HANDOVER.md` on a freshly fetched `origin/main`, and no `Scaffold::new` in `mod.rs`.
- Signature moment "Light pours in" in `mockups/LumenEtch/sequence/`: on show the light reach ramps 0 → 600 px over 200 ms bottom up; on an upshift the new gear lights at 70% in the same frame and fills to 100% in 50 ms (or the option the board picks, RESEARCH.md §7); at the limiter only the top dot strip strobes and the top edge holds a steady exit line in the shift colour.
- Cockpit only, inside 1440×560.
- Unit tests assert, without a GPU: PMMA n = 1.4905 at 589.3 nm (n_d 1.4906, V_d 53.15, R0 0.0388); θ_c 42.155° for n 1.49 and 42.14° for 1.4905; trapping for any n > 1.4142; uniform etch I(L) = 0.353, 0.435, 0.458 for λ 480, 600, 640; graded etch B = 0.002 at h 0, 100, 250, 400, 499 (Φ 1, 0.8, 0.5, 0.2, 0.002); capped graded etch ε 25 gives B = 0.001905 and 4.76% top escape; the 70% floor at 171.2, 214.0, 228.3 px; 92.1% top-edge exit; LED mixing distance 0.553 p.
- Recognisable parts: two 1 px polished face edges offset 6 px, the gear (Saira Condensed 800, cap 210) as frosted etch with a 1 px cut line, the 17-dot strip under a top LED bar, speed (Saira 300, cap 112, ghost 8s), 40 radial etched lines on a 200° arch with one LED each, an etched tyre plan, LED hot spots along the bottom edge and a bright top edge.
- The rest is [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md#exit-criteria), "Exit criteria".

## Where things are

| What | Where | Today (2026-12-01) |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | pre-research of 2026-11-28 |
| Brief copy, readme | [spec.md](spec.md), [README.md](README.md) | on `main` |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\lumen_etch\references\` with `SOURCES.md` (12 entries, 2 direct image URLs) | not verified on 2026-12-01 (Drive app not mounted); RESEARCH.md says no image bytes were saved |
| Penpot page | `07 · LumenEtch` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | none yet |
| Masters | `D:\FH6\dashes\lumen_etch\masters\` (Drive as fallback) | empty |
| Runtime assets | `assets/clusters/lumen_etch/` with its `ASSETS.md` | none (folder does not exist) |
| Recipe | `tools/asset-forge/src/recipes/lumen_etch.rs` | registered, empty body |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/LumenEtch_*.png` | 4 scaffold goldens (cockpit) |
| Handover shots | `docs/handover-shots/cluster-lumen_etch-*` | none |
| Renders | `mockups/LumenEtch/` (gitignored) | none |
| FH6 drive | `D:\FH6\dashes\lumen_etch\` | `research\` holds copies of `README.md`, `RESEARCH.md`, `spec.md`; `renders\goldens-main\` holds the 4 scaffold goldens; `boards\` and `masters\` empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
