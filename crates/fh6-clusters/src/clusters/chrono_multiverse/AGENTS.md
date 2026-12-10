# ChronoMultiverse: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `ChronoMultiverse` (`chrono_multiverse`), display name "Chrono Multiverse" |
| Build # and catalog row | build #23, catalog row 29 (a rebuild) |
| Category and shelf | Psychedelic, shelf 3 |
| Family | Fluid / Generative ([fluid-generative.md](../../../../../docs/design/families/fluid-generative.md)) |
| Target | `concept`: no real car. RESEARCH.md names Sachiko Kodama and Minako Takeno's ferrofluid installation "Protrude, Flow" (2001) as the benchmark, and the laboratory Rosensweig pattern as the physics benchmark |
| Views | cockpit (anchor (1920, 1835), envelope 1440 × 560) and hood (anchor (1920, 1760), envelope 1760 × 400; the crown widens to 1600 px and flattens to rise 24, gear compact cap 150) |
| Pattern-setter | no (the family's is `KineticLiquidMetal`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3C (sci-fi, retro, synthwave and abstract, by the phase 7 mapping for the Fluid / Generative family). Root AGENTS.md writes 3C's mandate for the VFD dashes; for this family 3C leads with the family spec: live physics under the readouts, a dark material lit by one hard softbox line and a G-driven specular, and stillness at idle.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the twelve pole caps strobe; the crown spike holds a steady `shift`; digits hold by hysteresis; the pool's rims and static parts stay at or under 0.20 relative luminance.
- DESIGN_BAR §5: primary-source constants (DGM10, the fluid's optical constants still open); extreme car specs and the sibling check against `FaradayMandala` and `KineticLiquidMetal` (DGM11); maths and optics pre-flight charts in RESEARCH.md before coding (DGM15); cockpit ↔ hood switches (DGM12); goldens on lavapipe in WSL only.
- Family spec: the fluid sits behind and below the glyphs; idle is still; near-white under 15% of lit pixels; the gear knocked out of the pool with a black keyline; `fluidSlosh` (T 0.62, ζ 0.35).
- Target `concept`: the benchmark is named in RESEARCH.md §1.
- Category Psychedelic, "A render must show": "A figure that is the solution of a named equation, driven by telemetry and still at idle. Symmetry, interference or morphing; colour only where the model produces it."
- Psychedelic and Abstract rules (CATALOG.md): every moving figure solves its named equation; pattern, never constant motion; the colour law (hue may change only across the rank-4 figure for a quantity of the model, from a ramp baked from the palette; gear, speed, shift lights and tach stay on their roles; red reserved); the colour budget measured outside the figure; baked assets dress the surface and never draw the figure; a solid figure is real 3D (mesh pass or computed facets with true normals).
- Real geometry and maths row: the Rosensweig instability; spikes above a critical field as a jump with hysteresis, flat below; k_c = √(ρg ÷ σ); ζ = A · Σ cos(k_i · x) over three wave vectors 120° apart; k₁ + k₂ + k₃ = 0, ζ unchanged by a 60° turn about a peak, peak spacing 2λ_c ÷ √3; λ_c independent of the field (linear onset only, see below).
- Brief's Risk line: black on black, so every cone keeps a 1 px rim at alpha ≥ 60 and the gear is an ink-filled pole piece, never a black ferro glyph (v1 shipped an opaque black box with a tiny gear); throttle passes the `snap` spring with a 2% deadband; 64 cone SDFs in a 1300 × 160 clip plus 4 drops, about 0.04 ms.
- Pre-research corrections: add the onset M_c² = (2/μ₀)(1 + 1/r₀)√(ρgσ) and the magnetic Bond onset 2(1 + 1/μ_r) = 2.921; "λ_c does not depend on the field" holds only at linear onset; "compression toward the front like a field gradient" runs against the measurements; the Phase 6 ferrofluid flipbook is Voronoi noise and cannot be the fallback; never show the field from above (that is `FaradayMandala`'s view).

## TJX's words

On this dash: none yet. `tjx-verdicts.md` does not name it, and no thread exists.

On its category (CATALOG.md, "Psychedelic and Abstract", 2026-11-28): "the fluid ones i want real geomatry and maths going on", and the psychedelic and abstract ones "will be insane", with textures made in ComfyUI, Blender and Penpot and "very complex geomatry on some".

On the liquid-metal directions that left this dash the ferrofluid crown (CATALOG.md, "Categories", 2026-11-28 08:20): "Let's have all 3 as seperate clusters". At 08:52 the oil-slick blob became `KineticLiquidMetal` (the thread's recommended option, TJX away) and this dash kept the ferrofluid crown.

On its family's pattern-setter `KineticLiquidMetal`, its first board, 2026-11-28 08:13: "looks not abstract enough it's boring" (CATALOG.md, that dash's brief).

On every dash: "exactly we want 2027 future not anything less just modern in all fairness" (2026-11-27, [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)).

## What it must never look like

- v1: an opaque black box with a tiny gear.
- `FaradayMandala`: a bright mercury mirror seen from above with standing-wave lattices; this dash is black, opaque, static spikes seen side-on. The audit found `FaradayMandala`'s centre a full-white disc that carries no reading and will trip the OLED's brightness limiter.
- `KineticLiquidMetal`: one chrome blob with an oil-film sheen. The audit found its rev arc grey with an unclear end and its G, slip and speed as bare text.
- A screensaver: spikes that move at idle, or noise that only looks like physics.
- A flipbook or sprite that draws the spikes (rule 5).
- The audit's concept-dash pattern ("Seen across the concept dashes"): bare speed and G text with no instrument round them, a row of small grey beads, large empty black areas. The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moments: the gear change as a field-collapse wave (each spike slumps to 30% and recovers on the upper branch, never vanishing; the glyph swaps in frame 1 and the rpm front stays exact), and the limiter crown (RESEARCH.md §7 recommends the ferrosoliton: one tall spike with its circular dip at the redline end, steady in `shift`, while only the pole caps strobe).
- Unit tests, without a GPU: k₁ + k₂ + k₃ = 0; ζ unchanged by a 60° turn; for APG 512A λ_c = 9.978 mm and peak spacing 11.522 mm; λ_c independent of ε; Bo_M,c = 2(1 + 1 ÷ μ_r) = 2.921 at χ 1.172; A_H(0) = γ ÷ g_h = 4.532 and ε_F = −0.2025 for γ 0.281, g_h 0.062; ζ ≡ 0 below the fold, and below ε = 0 on the rising branch.
- Recognisable parts of the benchmark: black fluid shown only by its highlights, hexagonal spikes that jump up at onset and hold still, the pole piece bristling with micro-spikes.
- Cockpit and hood views. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins |
| Sources | Drive `chrono_multiverse\references\SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\chrono_multiverse\references\` | none on D:; RESEARCH.md §2 lists 15 entries to fetch |
| Penpot page | `07 · ChronoMultiverse` | none yet |
| Masters | `D:\FH6\dashes\chrono_multiverse\masters\` | `prebuild-worktree\computed\` (`ferrofluid_fresnel_lut_master.png`, `ferrofluid_matcap_master.png`, `schwarzschild_lensing_lut_master.png`), not on `main`; no bespoke master yet |
| Runtime assets | `assets/clusters/chrono_multiverse/` | none (folder does not exist on `main`) |
| Recipe | [chrono_multiverse.rs](../../../../../tools/asset-forge/src/recipes/chrono_multiverse.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/ChronoMultiverse_0[1-4]_*.png` and `ChronoMultiverse_hood_0[1-4]_*.png` | eight scaffold goldens |
| Renders | `mockups/ChronoMultiverse/` (local); `D:\FH6\dashes\chrono_multiverse\renders\` | `renders\goldens-main\` holds copies of the eight scaffold goldens |
| Boards | `D:\FH6\dashes\chrono_multiverse\boards\` | empty |
| Research copies | `D:\FH6\dashes\chrono_multiverse\research\` | README.md, RESEARCH.md, spec.md |
| Handover | `HANDOVER.md` in this folder | none yet |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Psychedelic follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
