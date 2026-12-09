# ChronoEventHorizon: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they and this file differ, they win. Read in this order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). Then read [RESEARCH.md](RESEARCH.md) in full before any other step.

## Catalog row

| Field | Value |
|---|---|
| Dash | `ChronoEventHorizon` (`chrono_event_horizon`), display name "Chrono Event Horizon" |
| Build # and catalog row | build #19, catalog row 22 (a rebuild) |
| Category and shelf | Sci-Fi, shelf 1 (the category's lead dash) |
| Family | Sci-Fi, FUI / film dialect ([sci-fi.md](../../../../../docs/design/families/sci-fi.md)) |
| Target | `concept`: no real car; one named benchmark the visual review uses. RESEARCH.md names Gargantua's disk from *Interstellar* (James et al. 2015) for the shape, and Luminet 1979 and NASA Goddard 2019 for the brightness asymmetry |
| Views | cockpit only (anchor (1920, 1835), envelope 1440 × 560); no hood variant |
| Pattern-setter | no (the family's is `RetroCyber`) |
| Status on `main`, 2026-12-01 | ☐ not started: `mod.rs` is the scaffold |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

## Who leads

Design Council hat 3C (Retro-Futurist VFD and Cyberpunk Art Director). Root AGENTS.md writes 3C's mandate for the VFD dialect (`RetroCyber`, `SynthwaveOutrun`); this dash is the film dialect of the same family, so 3C leads with the family spec's FUI rules: hairline structure, procedural geometry, a three-term neon light, glitch only as an event.

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens (`RetroCyber` for the family) and the references before Penpot, and run `kit-and-prebuild-reuse-gate`.
- DESIGN_BAR §4: only the curved 15-pod strip strobes; the Einstein ring closes steady in `shift`; digits hold by hysteresis; static structure (funnel, labels) stays at or under 0.20 relative luminance.
- DESIGN_BAR §5: vet the ComfyUI shear texture at 1:1 (KPR8); constants from primary sources (DGM10); a sibling check against `GeodesicWell` (DGM11); goldens on lavapipe in WSL only.
- Family spec (Sci-Fi): one graphic language, rationed greeble, the screen as a 3-state machine with the sector boot; no hue-coded bars, no glow on ranks 4 and 5, everything outside the figure off.
- Target `concept`: the benchmark is named in RESEARCH.md §1; departures from it (beaming kept, frozen when parked) are listed.
- Category Sci-Fi, "A render must show": "A piece of future or film hardware that still reads as a dash first: gear, speed and shift lights at a glance."
- Real geometry and maths row: light bending round a Schwarzschild black hole; shadow edge at b_c = (3√3 ÷ 2) r_s = 2.598076 r_s; a deflection table α(b ÷ r_s) from the exact integral, built at load, serves every mass, so "mass is rpm" is a zoom of one map; α = 0.020300 rad at b = 100 r_s.
- [optics.md](../../../../../docs/specs/optics.md) §12.1: Doppler beaming changes intensity only, never hue; red stays reserved.
- Brief's Risk line: true black is transparent on this overlay, so the shadow reads only through the scrim or the feathered dimming pad (alpha up to 140 × (1 − scrim)), which keeps the gear at 7:1 or better at 0% scrim; lensing uses the analytic two-image approximation, never ray-marching; no red or blue Doppler hues.
- Pre-research corrections: 78° gives 1100 × 220, not 1100 × 190 (that is 80.05°); at m = 1.15 the lensed arch tops at 316 px, near the 320 px envelope top, so the 1200 × 520 pass is too short; the disc's near side crosses the gear numeral.

## TJX's words

On this dash: none yet. `tjx-verdicts.md` does not name it, and no thread exists.

On its category, target and maths:
- On concept dashes, 2026-11-28: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search" (CATALOG.md, "Target: what a dash is measured against").
- On dashes with a figure from a model, 2026-11-28: "the fluid ones i want real geomatry and maths going on" (CATALOG.md, "Real geometry and maths").

On every dash (from [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- Early procedural-only previews, 2026-11-23: "force it to use blender and comfyui, we want the best not subpar".

## What it must never look like

- Saturn: a disk with no broad far-side arch (RESEARCH.md §9.2).
- Marck's blue-to-red disk: no Doppler hue shifts.
- The Phase 6 `assets/scifi/plate_accretion_disk.png`: a picture that draws the whole black hole with a fixed orange arc; never used.
- `GeodesicWell`'s gravity well: the funnel stays small at rank 4 and the hole's arch leads, so the two cannot be mistaken at thumbnail size.
- A disk that turns at idle: parked means frozen.
- A screensaver or ornamental glow in place of a dash: gear, speed and shift lights read first.
- The audit's concept-dash pattern (D:\FH6\audit\2026-12-01\findings.md, "Seen across the concept dashes"): a gear lens in the middle, bare speed text, a row of small grey beads, large empty black areas. The audit has no section for this dash.

## Done means

The Done rule ([CATALOG.md, "The auto-chain"](../../../../../program/phases/07-cluster-factory/CATALOG.md#the-auto-chain)): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` has no `Scaffold::new`. This dash's own bar on top of that:
- Signature moment: mass is rpm. The shadow and lensing grow with rpm (mass scale m 0.8 to 1.15), and at the shift rpm the lensed arc and photon ring close into a full, steady Einstein ring in `shift` while only the strip strobes; the gear change has its own moment (RESEARCH.md §7 recommends the plunge).
- Unit tests, without a GPU: b_c = 2.598076; α(100) = 0.020300, α(10) = 0.236136, α(5) = 0.590396, α(3) = 1.719388; α + ln(b/b_c − 1) within 0.001 of −0.4002 at b/b_c − 1 = 10⁻⁵; the m = 0.8 and 1.15 lookups equal the m = 1 table scaled; at 78° the far-side images at 3.354 r_s (ISCO) and 6.753 r_s (12 r_s) within 0.5%; 60% receding brightness at the ISCO; flux peak at 4.083 r_s; w(2) = 2, w(5) = 4.
- Recognisable parts of the benchmark: a thin disk crossing in front of the shadow, the broad far-side arch over the top, a thin photon ring at the shadow edge.
- Cockpit view only. The rest of the exit bar is CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | Today |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) | written 2026-11-28 by pre-research |
| Brief copy and README | [spec.md](spec.md), [README.md](README.md) | exist; the catalog brief wins |
| Sources | Drive `chrono_event_horizon\references\SOURCES.md` (link in RESEARCH.md §2) | not verified on 2026-12-01 (Drive not mounted) |
| Reference photos | `D:\FH6\dashes\chrono_event_horizon\references\` | none on D:; RESEARCH.md §2 lists 12 URLs to fetch |
| Penpot page | `07 · ChronoEventHorizon` | none yet |
| Pre-build kit | `assets/clusters/chrono_event_horizon/prebuild/` | README.md, manifest.json, sheet.png (`accretion_shear_filaments`, seed 190001; no runtime copy) |
| Masters | `D:\FH6\dashes\chrono_event_horizon\masters\` | `prebuild-worktree\` holds the kit sheet, `computed\keplerian_shear_flow_master.png`, `computed\schwarzschild_lensing_lut_master.png` and `swatches\black_chrome_ring_swatch\`, which are not on `main`; no bespoke master yet |
| Runtime assets | `assets/clusters/chrono_event_horizon/` | only `prebuild/` |
| Recipe | [chrono_event_horizon.rs](../../../../../tools/asset-forge/src/recipes/chrono_event_horizon.rs) | registered, empty |
| Ledger rows | `assets/ASSETS.md` | three rows for the `prebuild/` files |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `rpm`, `max_rpm`, `gear`, `speed` (the scaffold's row) |
| Goldens | `tests/golden/images/ChronoEventHorizon_0[1-4]_*.png` | four scaffold goldens |
| Renders | `mockups/ChronoEventHorizon/` (local); `D:\FH6\dashes\chrono_event_horizon\renders\` | `renders\goldens-main\` holds copies of the scaffold goldens |
| Boards | `D:\FH6\dashes\chrono_event_horizon\boards\` | empty |
| Research copies | `D:\FH6\dashes\chrono_event_horizon\research\` | README.md, RESEARCH.md, spec.md |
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
