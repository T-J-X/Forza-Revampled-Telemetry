# VernierLoupe: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread working on this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md).

## Catalog row

| Field | Value |
|---|---|
| Dash and snake name | `VernierLoupe` (display name "Vernier Loupe"), `vernier_loupe` |
| Build # and catalog row | build #17, catalog row 31 |
| Category and shelf | Liquid Glass, shelf 2 (`crates/fh6-clusters/src/catalog.rs`) |
| Family | Liquid Glass ([family spec](../../../../../docs/design/families/liquid-glass.md)) |
| Target | `concept`: no real car. The idea comes from the brief and the category; step 1 names one benchmark, a real object the visual review measures against. Here it is the Rolex Cyclops date lens ([RESEARCH.md](RESEARCH.md) §1) |
| Views | cockpit and hood |
| Pattern-setter | no (the family's pattern-setter is `LiquidGlass`) |
| Status on main, 2026-12-01 | ◐ in progress: `mod.rs` on `main` is still the scaffold; the built dash is on the branch `claude/dash-vernier_loupe` (draft PR #55) |

The build-order table in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table.

## Who leads

Design Council hat **3A**, the Optical Glassmorphism director. Root AGENTS.md's 3A mandate: separate drops of clear synthetic sapphire (n_d 1.768, no frost) over OLED black, each a real `fh6_kit::OpticalGlass` object; the light lives under the glass and a dome over a numeral magnifies it; thin rims from one studio; never a frosted or tinted panel, a painted rim, a fresnel band or a texture inside the glass. The director owns the Penpot page, the signature moment and the design section of the closing review.

## Rules that bind it

- **Five-golden inspection and reuse gate** ([DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1): done at step 1 ([RESEARCH.md](RESEARCH.md) §11.3, §11.4 on the branch); repeat before any new Penpot change or asset job.
- **Behavioural fidelity** (DESIGN_BAR §4): the ring dark past the fill until its stage; discrete cues on the threshold frame; the readouts held on the limiter; static parts at or under 0.20 luminance in `visual-review static`.
- **Failure-mode gates** (DESIGN_BAR §5): 1:1 vetting of the studio plate (`KPR8`; the closing audit found a seam at u = 0.5) and raw-material prompts (`KPR9`); both envelopes, cockpit 1440×560 and hood 1760×400, and a square emblem in the logo zone (`AHP11`); a 3× macro of the loupe's outline and rings (`AHP12`); parked and dimmed GPU cost (`OOP9`); hood legibility over a white bonnet (`OOP6`); goldens on lavapipe in WSL only (`DGM13`); the gear `10` and the post-shift lights (`DGM14`).
- **The glass rule** (CATALOG.md, "Glass, and the two glass categories"): clear optical glass through `fh6_kit::OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md); no frost, no flat tint, no painted rim, no fresnel band. The pre-research found that the brief's optional baked normal map would break this rule, so it is not used.
- **Family** ([liquid-glass.md](../../../../../docs/design/families/liquid-glass.md)): one piece per instrument, no backing panel; numerals where their lens tilts under 22°; pieces at rest at least 3 blend lengths apart; the strobing strip at most 42 px tall; brightness follows rank (the gear brightest); labels dimmed by light, not alpha; only the shift strip strobes.
- **Category line** (Liquid Glass, CATALOG.md "Categories"): a render must show "Clear glass that reads by how it bends and catches light. No frost, no flat tint, no painted rim."
- **Maths row** (CATALOG.md, "Real geometry and maths"): a contact magnifier (truncated ball lens) and the vernier. m = n ÷ (n − (n − 1) · t ÷ R); least count = main division ÷ N. For n = 1.7682, t ÷ R = 1 gives m = 1.7682 and the aplanatic point gives m = n² = 3.1265; ten divisions over nine of 100 rpm read to 10 rpm.
- **Pre-research corrections** (brief, "Checked by pre-research", which wins over the brief text): the loupe is round because the kit's 170×110 lens magnifies only across the rail; ×2.5 gives the most even field (×3.2 folds at 0.89R); a full vernier cannot fit inside the loupe; the baked normal map breaks the glass rule.
- **Flash and telemetry** (CATALOG.md): only the ring of light strobes, and only on `Signals::on_limiter` (10 Hz, 50% duty; the shared breath in reduced flash), steady in the shift lamp from the shift rpm (2026-12-10: the rev limiter moved into the ring by Lead · Design's ruling; `RESEARCH.md` §14); tyre slip and torque stay unverified until the real-game check, so the G-lens rim falls back to body slip.
- **Brief's Risk line** ([spec.md](spec.md)): a sliding magnifier reads slower in peripheral vision than a filled bar and a lensed hairline scale can shimmer, so the 4 px fill carries the coarse reading and the loupe adds precision; scale and lattice render into clipped, mip-mapped targets; on the hood the rail widens to 1500 px with a legibility halo of alpha at most 0.55.

## TJX's words

On this dash: none recorded. The branch's `HANDOVER.md` quotes no TJX verdict, and the parts of the dash thread read on 2026-12-01 hold none.

On the family, category and target:
- On the Liquid Glass pilot direction, 2026-11-27 ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), "Loved"): "exactly we want 2027 future not anything less just modern in all fairness".
- On the first Liquid Glass render (tjx-verdicts.md, "Rejected"): "2027 future not anything less".
- On a murky single-slab Liquid Glass (tjx-verdicts.md, "Rejected"; no date given there): "liquid ass".
- On a flat outline sheet of `VisionSpatialGlass` (tjx-verdicts.md, "Rejected"): "This is ass".
- On the `VisionSpatialGlass` boards, 2026-11-28 (tjx-verdicts.md, "Loved"): "This is on path to being insane holy! Love this how it's going".
- On early procedural-only previews, 2026-11-23 (tjx-verdicts.md, "Rejected"): "straight factory"; "force it to use blender and comfyui, we want the best not subpar".
- On `concept` dashes, 2026-11-28 (CATALOG.md, "Target"): "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search".
- 2026-12-01, on all threads (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- **A lens that smears the scale it magnifies.** The audit of 2026-12-01 found the figure under the loupe illegible and a "2" where the rail reads between 4 and 5. The Liquid Glass orchestrator (findings of 2026-12-01, `D:\FH6\dashes\vernier_loupe\review\orch-lg\FINDINGS_2026-12-01.md`) still found the neighbours of the centre figure soft and doubled ("53" reads "55").
- **A bevelled rectangle round the speed.** The audit and the orchestrator found the speed's bar magnifier reads as a mitred picture frame with a painted outline: the panel and painted rim the family rules out.
- **Lens-in-lens rings and a dotted outline.** An outer dark disc plus a drawn-looking grey ring at about 0.86 R; at the limiter a dotted 1 px lilac outline and a ring of orange-brown blobs (orchestrator; closing audit `AHP12`).
- **Empty black binnacle** with small parts floating in it (audit), and the shared skeleton the audit saw across the concept dashes: a gear lens in the middle, the speed as plain text, a row of small beads, a wordmark.
- **The pilot's look:** no capsules, no curved rod, no meniscus bead, no info capsules of the pilot's proportions (RESEARCH.md §11.3, §12.1). Told apart from `LiquidGlass` by one straight hairline rail with a moving round loupe; from `SapphireMystery` by the loupe moving over a linear scale.
- **Murky, tinted or frosted glass; one slab with blobs; flat modern widgets** (tjx-verdicts.md, "Rejected").
- **A reading that runs past the data** (the first build's carriage ran about 145 rpm ahead in a pull and overshot onto the limiter; fixed in fix round 1).

## Done means

- The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds both `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- This dash's own bar:
  - Signature moment, the tape whip (v2, coordinator option 1, 2026-12-08: the fixed loupe is the hero): on an upshift the tape under the loupe slides back on the ribbon spring, its ticks smear by the image's velocity and snap sharp when it settles, a light laps once round the ring of light; over the last 300 rpm before the shift point the loupe swells to the aplanatic ×n² (×3.13) and the whole print stays inside the field; at the shift rpm the ring of light lights whole and steady in the shift lamp, and on the limiter only the ring strobes (its lit phase wider, with a white-hot core) while the gear pulses.
  - Maths to assert in tests (no GPU): centre magnification ×2.5 at rest and ×3.1265 at the swell's end; magnified tick spacing 2.5 × the division within ±4% at the loupe's centre; least count 10 rpm from a 10-over-9 vernier of 100 rpm divisions; the reading never runs past the data.
  - Recognisable parts (v2): one large fixed round loupe magnifying its own print (the rpm to 10, a sliding tape and a 10-over-9 vernier) through the kit's detail plane, a ring of light outside its rim that is the rev limiter (no pods: TJX, 2026-12-09), the speed under a straight cut-corner slab with an mph tape, the gear under a cut-corner prism, the G-lens over a dot lattice. The loupe is the only round lens (orch-reviewers v3, TV5).
  - Both views, cockpit and hood, inside their envelopes.
- Everything else: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) on `main` (pre-research of 2026-11-28); sections 11 and 12 (step 1 and fix round 1) are on the branch `claude/dash-vernier_loupe` | branch version is the current one |
| Sources | `RESEARCH.md` §10 and §11.2; Drive `vernier_loupe\references\` with `SOURCES.md` (link in CATALOG.md "Pre-research") | Drive not mounted on 2026-12-01; unverified here |
| Reference photos | Drive `vernier_loupe\references\` (`ref_03_cyclops_hero_photo.jpg` is the Cyclops over the date; `ref_04` is a loose crystal) | unverified here |
| Penpot page | `07 · VernierLoupe`, IDs in the branch's `README.md` | exists |
| Masters | Drive `FH6 WheelDash v2 - 4K Masters\vernier_loupe\` (8 files listed in the branch's `ASSETS.md`); `D:\FH6\dashes\vernier_loupe\masters\` (5 files copied); `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\masters_round1\` | both D: copies exist (the E: scratch moved to D: on 2026-12-08) |
| Runtime assets | none on `main` (no `assets/clusters/vernier_loupe/`); `loupe_studio_env.png` and `ASSETS.md` on the branch | branch only |
| Ledger rows | `assets/ASSETS.md` names none; the per-folder `ASSETS.md` on the branch | the coordinator regenerates the shared ledger after a merge |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | `main` has the scaffold row; the branch's row is updated |
| Goldens | `tests/golden/images/VernierLoupe_*.png` and `VernierLoupe_hood_*.png` (8) | `main`: the scaffold's; the branch's lavapipe write is uncommitted in the dash worktree |
| Renders | the dash worktree's `mockups/VernierLoupe/`; `D:\FH6\dashes\vernier_loupe\renders\` (87 files); first-build set in `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\vernier_loupe\first_build_mockups\` | exist |
| Review images | `D:\FH6\dashes\vernier_loupe\review\` (with `orch-lg\`) | exist |
| Boards | `D:\FH6\dashes\vernier_loupe\boards\` (4 board exports from the scratch folder) | exists |
| Research copy | `D:\FH6\dashes\vernier_loupe\research\` | exists |
| Shared code added by the branch | `tools/asset-forge/src/hero/studio.rs` (glass-family studio helpers) and `VirtualLight::snap` in `crates/fh6-clusters/src/common/mod.rs` | branch only |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Motorsport, Hypercar, Apple Vision, Supercar come first; Liquid Glass follows in catalog order, on spare lane time.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
