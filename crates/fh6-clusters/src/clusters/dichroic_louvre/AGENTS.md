# DichroicLouvre: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for every cell below, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash | `DichroicLouvre` (`dichroic_louvre`), `ClusterTheme::DichroicLouvre` |
| Build # and catalog row | build #44, catalog row 32 |
| Category and shelf | Liquid Glass, shelf 5 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Liquid Glass, spec [liquid-glass.md](../../../../../docs/design/families/liquid-glass.md); pattern-setter and reference build `LiquidGlass` ([its folder](../liquid_glass/README.md)) |
| Target | `concept`: no real car. [RESEARCH.md](RESEARCH.md) §1 names the benchmark: James Carpenter Design Associates' "Dichroic Light Field" fin facade, Millennium Tower, New York (1994 to 1995) |
| Views | cockpit only |
| Pattern-setter | no |
| Status on main, 2026-12-01 | ☐ not started; [mod.rs](mod.rs) is the shared scaffold |

## Who leads

Design Council hat **3A**, the optical glassmorphism director (Liquid Glass and spatial glass; [phase 7 AGENTS.md](../../../../../program/phases/07-cluster-factory/AGENTS.md)). Root AGENTS.md's 3A mandate: separate pieces of clear synthetic sapphire over OLED black, each a real optical object through `fh6_kit::OpticalGlass`; the light lives under the glass; thin rims from one studio that swing with lateral G; the optics in [optics.md](../../../../../docs/specs/optics.md); never a frosted or tinted panel, a painted rim, a sheen or fresnel band, or a texture inside the glass.

## Rules that bind it

- **DESIGN_BAR §1** ([DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md)): the five goldens at 1:1 (`LiquidGlass` is this family's), the Drive `dichroic_louvre\references\` folder and the reuse gate before Penpot.
- **DESIGN_BAR §4**: the 15-pod strip is the only part that strobes; the arch changes state once at the shift point and holds; edge-on fins at hairline alpha; static parts at or under 0.20 luminance.
- **DESIGN_BAR §5**: KPR8 on any studio or fin asset; AHP11 envelope (the 200° arch is about 1138 × 331 px); OOP9 parked GPU cost; DGM10 the stack constants from optics.md and its sources; DGM11 rev ranges from a 4,500 rpm diesel to 12,000+ and an EV; DGM14 gear 10 on the pad; DGM13 lavapipe goldens.
- **The glass rule** (CATALOG, "Glass, and the two glass categories"): clear optical glass through `fh6_kit::OpticalGlass` and optics.md; no frost, no flat tint, no painted rim, no fresnel band. The brief's "accent only in a grazing fresnel sheen" is a fresnel band; RESEARCH.md §4.4 replaces it with the real reflected colour R(θ) as a glint.
- **Family spec**: separate pieces, light under the glass, one studio whose rig swings with lateral G, numerals where their lens tilts less than 22°, a strobing strip at most 42 px tall; gear Saira Condensed, speed Saira with tabular figures, labels Titillium Web 600 caps; brightness follows rank and the gear is the brightest thing on the dash.
- **Liquid Glass category, "A render must show"**: "Clear glass that reads by how it bends and catches light. No frost, no flat tint, no painted rim."
- **Maths row** (CATALOG, "Real geometry and maths"): the quarter-wave stack R = ((n₀ n_L^(2N) − n_s n_H^(2N)) ÷ (n₀ n_L^(2N) + n_s n_H^(2N)))², the tilt shift λ_c(θ) = λ_c(0)·√(1 − sin²θ ÷ n_eff²), and R + T = 1. Tests assert 0.998704 for eight pairs of 2.35 and 1.46 on 1.52 at 550 nm, and R + T = 1 at every wavelength and angle.
- **Pre-research corrections** (the brief's "Checked by pre-research" line, which wins): n_eff = 1.7538, not √(n_H n_L); the catalog stack reflects near-white yellow, so a third-order stack is recommended; the 200° arc's end fins overlap; a face-on fin mirrors black, so backlit fins are recommended; the arch's shift-colour step needs hysteresis to stay under the 3 Hz rule.
- **optics.md §9 "Multilayer stacks"** (on main since `f20d1e56`, 2026-11-28): the kit now computes stacks on the CPU (`optics::multilayer`, `quarter_wave_stack`, `multilayer_colours`, `stack_effective_index`, `angle_shifted_wavelength`). It reads the third-order main band at 519.2 to 584.7 nm, with side lobes at 0.507 near 511.2 and 595.2 nm; RESEARCH.md §4.3 gave 510.5 to 596.0 nm, which counted the lobes.
- **Flash and telemetry** (CATALOG): only the strip strobes; the arch never flashes and never changes state faster than 3 Hz; tyre slip, tyre temperature and slip ratio are decoded, offset confirmed at check C, so their parts say so in the handover.
- **Risk line** (brief): fin faces at 45% intensity or less, bloom on fin edges only, accent at most a 10% sheen, a dimming pad that keeps the gear at 7:1 or better, edge-on fins at hairline alpha; perf about 0.12 ms.

## TJX's words

TJX has given no verdict on this dash itself. On its family and category ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) unless noted):
- 2026-11-27, on the `LiquidGlass` pilot direction (every piece a real lens): "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-27, on the first Liquid Glass render (flat-faced glass pills, dated in CLUSTER_PROMPT.md step 5): "2027 future not anything less".
- On a murky single-slab Liquid Glass (date not given on that page): "liquid ass".
- 2026-11-28 (CATALOG, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".

## What it must never look like

- **"liquid ass"**: one frosted, tinted slab instead of clear separate pieces. Each fin is its own piece of glass over black.
- **The first Liquid Glass render**: flat-faced pills with thin rims in the style of today's phone widgets.
- **Family "Is not"**: a slab with blobs on it, a frosted or tinted panel, a painted rim, sheen or fresnel band, a texture inside the glass, a caustic wallpaper, colour splitting the glass's thickness cannot produce.
- **A painted colour**: the fin colours come from the stack, fitted to the palette's primary by design wavelength; a swatch-exact saturation would be a painted tint (RESEARCH.md §9 item 3).
- **A wall of light**: 28 face-on fins out-shouting the gear (brief's risk).
- **Audit findings on the Liquid Glass siblings** (2026-12-01): a speed figure in a bevelled rectangle (`VernierLoupe`), unlit shift lights as small dark dashes and readouts floating with no glass of their own (`LiquidGlass`), and the concept-dash skeleton (gear lens centre, plain-text speed right, beads above, wordmark below).
- **A sibling**: `ShibuyaChromaticPrisma` (a fan of spectral lines from one prism), `KineticLiquidMetal` (a continuous thin-film rainbow over a metal blob). The tell: a regular comb of fins on an arch, half hairlines and half panes, two complementary colours per pane.
- **The Lycurgus Cup**: colloidal dichroism with no angle shift (RESEARCH.md §1 counter-example).
- No findings of its own reviews yet; the audit of 2026-12-01 has no section for this dash.

## Done means

- The Done rule (CATALOG, "The auto-chain"): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- The signature moment works from telemetry: fins turn face-on in order as rpm passes each fin's threshold; at the shift rpm the whole arch changes state in one frame (the complement flip of RESEARCH.md §7, or the brief's step to the shift colour if the board chooses it), entering at the shift rpm and leaving 2% of max rpm lower after at least 200 ms, steady, while only the strip strobes at 10 Hz; on an upshift the fins roll back edge-on from the right as the rpm falls, with no added delay; in a corner the reflected glint slides across the fins with the G-driven light.
- The unit tests assert, without a GPU: 0.998704; R + T = 1 to 10⁻¹² with T from the matrix; band centres 527.2 nm at 30° and 503.3 nm at 45°; the third-order main band of optics.md; rgb(R) + rgb(T) white within 10⁻⁶ at four angles; projected fin width 1 px at 90° and 18 px at 0°; all fins edge-on at idle and face-on at the shift rpm; nothing moves at constant rpm.
- Cockpit view only. Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 |
| Brief copy | [spec.md](spec.md) | copy of the catalog brief; the catalog wins |
| Sources and reference photos | Drive `FH6 WheelDash v2 - 4K Masters\dichroic_louvre\references\` with `SOURCES.md` | 15 references listed in RESEARCH.md §2; no image bytes saved; Drive not mounted on 2026-12-01, contents unverified |
| Penpot page | `07 · DichroicLouvre` ([PENPOT.md](../../../../../docs/design/PENPOT.md)) | not created; IDs not recorded |
| 4K masters | `D:\FH6\dashes\dichroic_louvre\masters\` (Drive fallback) | empty |
| Pre-build kit | none: [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) lists the dash as procedural only by its brief | `assets/clusters/dichroic_louvre/` does not exist |
| Recipe | [dichroic_louvre.rs](../../../../../tools/asset-forge/src/recipes/dichroic_louvre.rs) | registered, empty |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | none |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row: `rpm`, `max_rpm`, `gear`, `speed` |
| Goldens | `tests/golden/images/DichroicLouvre_01_idle.png` to `_04_drift_braking.png` | four goldens of the scaffold frame |
| Handover shots | `docs/handover-shots/cluster-dichroic_louvre-*` | none |
| Renders | `mockups/DichroicLouvre/` (git-ignored) | none |
| FH6 drive | `D:\FH6\dashes\dichroic_louvre\` with `research\`, `boards\`, `masters\`, `renders\` | `renders\goldens-main\` holds the four scaffold goldens; the rest is empty |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
