# ValkyrieLmp1: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that works on this dash reads, in this order: this `AGENTS.md`, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md), then [RESEARCH.md](RESEARCH.md) and [HANDOVER.md](HANDOVER.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits that table.

| Field | Value |
|---|---|
| Dash, snake name | `ValkyrieLmp1`, `valkyrie_lmp1` |
| Build #, catalog row | build #9, catalog row 13 |
| Category, shelf | Hypercar, shelf 4 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation`: the Aston Martin Valkyrie's own display leads; step 1 produces a feature inventory of the real display and lists every deliberate change. The real display is a screen on the steering wheel, so step 1's rule applies: take its parts, not its shape |
| Views | cockpit and hood |
| Pattern-setter | no (the family's is `BoschDdu`) |
| Status on `main`, 2026-12-01 | ✅ done: merged at `fbbd50a` (PR #19; the catalog commit `59dc9efa`). Merged is not accepted: TJX has given no verdict on this dash, and the "Design sign-off board" thread plans a rework of every built dash on a `claude/rework-*` branch |

## Who leads

Design Council hat **3B** (Race Dash under the phase 7 mapping; the panel's design director ran with the 3B hat). Root AGENTS.md's 3B section names `BoschDdu` and asks for "a sharper 16-LED CARTEK rev-limiter strobe and deeper carbon specular bevels"; this dash follows its own real wheel instead (1 + 8 + 1 lights, forged carbon).

## Rules that bind it

- [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §1: the five goldens and the references before any board change; this dash skipped it before Penpot (AHP1 no, closing line 41).
- DESIGN_BAR §4: shift lights fill in hardware order and engage on the threshold frame; the free-roam fallback shows no dead lap or sector boxes; no static part over 0.20 luminance.
- DESIGN_BAR §5: asset vetting at 1:1 (the knurl seam and the SDXL marks on the left shoulder are open), AHP11 (1000+ hp and a square emblem were never rendered), the 3x macro crop (the knurl aliases), parked GPU cost, `bezel::level_alpha` and `housing::shown` for the face-off variant, DGM14 (gear 10 NOT ASSESSED), goldens on WSL lavapipe only.
- Family spec: an honest race display; every lamp has a threshold, a priority and a real telemetry source; nominal states neutral; `shift` is the strip's alone; no ornamental glow; data aligned, not boxed.
- The Race Dash "pure professional" asset rule (CATALOG, "Glass, and the two glass categories").
- Target `recreation` with the wheel-screen rule (CLUSTER_PROMPT step 1): the Valkyrie's parts (1 + 8 + 1 blue lights, a round counter numbered to the limiter with the gear at its centre, gold rotaries beside the screen, forged carbon) on a landscape cluster.
- Hypercar category, "A render must show": "A mechanism, movement or structure seen working. Every part looks machined, jewelled or raced."
- The brief's category note: the Porsche 963 and McLaren references are benchmarks only.
- "Real geometry and maths": no row for this dash.
- The brief's Risk line: delta-mode LEDs mistaken for shift lights. The delta crown was dropped (lap fields not verified), so the risk is now the reverse: only the strip may change state on the limiter.
- Flash and telemetry: decoded and verified fields only; TC and ABS are this thread's own derived lamps, labelled derived until real-game check C; lap, tyre-temperature and slip-ratio fields are not used.
- Housing: the forged-carbon wheel face is the real display's own hardware and is on by default; the OSD's Housing row turns it off, and everything else must stay legible then (TJX, 2026-11-29, below).

## TJX's words

TJX has given no verdict on this dash's look. tjx-verdicts.md does not name it. The words on record in its thread (HANDOVER.md):
- 2026-11-29, on resume: "remember we also have a version of this without the slab"
- 2026-11-29, on disk space: "use disk e for all for now"
- 2026-11-29, on goldens: "Cloud lavapipe only"; 2026-11-30, relayed by the coordinator: "Merge PR #76 now"

On every dash's logo zone (VisionSpatialGlass RESEARCH.md §11, 2026-11-29): "car brands do have to change when you change car or the user can add there name in the OSD". On every dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md), 2026-11-27): "2027 future not anything less". On early procedural previews (tjx-verdicts.md, 2026-11-23): "force it to use blender and comfyui, we want the best not subpar". No verdict names the Race Dash family or the Hypercar category.

## What it must never look like

- The rejected patterns closest to this dash ([tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md)): procedural-only hardware ("straight factory"), one slab with blobs stuck on, flat modern widgets, a material that shows only at 2x zoom.
- A forged carbon that reads as "crushed foil or a plastic bag" (the cold reviewer at seed 2911) or as "blurred grey camouflage" (the audit); flat grey lozenge buttons; gold rings that look pasted on.
- A generic arc tach with TC and ABS as plain text (the audit): the recreation needs a side-by-side with the real wheel display.
- Siblings it must not be mistaken for: `BoschDdu` (anodised body, black glass face, 2 + 6 + 2 brow LEDs and side columns, a small 270° gauge with the gear in a beam), `AmgOneF1` (F1 wheel display, wheel-rim shift lights), and `RevueltoCorsa`, whose brief asks for larger, flatter forged chips than this dash's (HANDOVER "What sibling dashes must know"). The tunnel motif is shared with `AmgMbuxSuperscreen` and `VisionSpatialGlass` as an idea only; here it sits inside the counter as its depth.
- Open review findings to remove: the knurl aliasing and seam at 9 o'clock, the spun caps' streak across the key and doubled under G, the face darker and coarser than the real wheel's silver marble, the hood as a 0.7 copy of the cockpit, the gear entry crossing "RPM x1000" for two frames.

## Done means

The Done rule (CATALOG.md, "The auto-chain"): on a freshly fetched `origin/main`, this folder holds `RESEARCH.md` and `HANDOVER.md` and `mod.rs` does not contain `Scaffold::new`. That holds today. Done is not TJX's acceptance: the rework by the design sign-off board is still to come.

This dash's own bar on top of that:
- The signature moment, as shipped: the ten lights fill outside-in from 0.75 of the shift point and take `shift` at it; on the limiter only the strip strobes at 10 Hz while the arc holds `primary`, the tunnel steady `primary` and the red band full `warning`.
- Both views: cockpit inside 1440 x 560 round (1920, 1835) and hood inside 1760 x 400 round (1920, 1760), face on and face off.
- The recognisable parts, checked as the frozen inventory F1 to F11: forged carbon readable at full frame, a round counter at least 40% of the window wide numbered 0 to ceil(limiter) (0 to 12 on an 11,100 rpm car), blue lit arc, exactly 10 lenses (8 in the partition, 1 on each shoulder), gear centred on the dial, tabular speed, TC and ABS lamps dark unless derived, gold knurled rings read as machined metal.
- Tests: `scale_top_rounds_the_limiter_up`, `numerals_never_crowd_at_any_scale_top`, `layout_stays_inside_the_envelopes_and_clear` pass (`cargo test -p fh6-clusters valkyrie_lmp1`).
- Every other exit criterion: CLUSTER_PROMPT.md "Exit criteria".

## Where things are

| What | Where | State on 2026-12-01 |
|---|---|---|
| Research note | [RESEARCH.md](RESEARCH.md) (six passes) | exists |
| Handover | [HANDOVER.md](HANDOVER.md) | exists |
| Sources | RESEARCH.md "Sources" and pass 3 | exists; no Drive `references\` folder or `SOURCES.md` (AHP1 no) |
| Reference photos | R1 (Aston Martin's press interior) and R2 (the licensed replica's dashboard), images 13 and 40 of the TweakTown replica review; looked at in the browser, not copied | not stored anywhere |
| Penpot page | `07 · ValkyrieLmp1` (`0642f537-df59-8061-8008-fdd5a2ae4179`), ids in [README.md](README.md) | exists; no board PNG saved |
| 4K masters | Google Drive `FH6 WheelDash v2 - 4K Masters\valkyrie_lmp1\` (list in HANDOVER "Assets and masters") | listed in the handover; Drive was not mounted on 2026-12-01, so unverified here |
| Runtime assets | [assets/clusters/valkyrie_lmp1/](../../../../../assets/clusters/valkyrie_lmp1/) and its [ASSETS.md](../../../../../assets/clusters/valkyrie_lmp1/ASSETS.md) | `wheel_{cockpit,hood}_k{0,1,2}.png` and `prebuild/` |
| Recipe | [recipes/valkyrie_lmp1.rs](../../../../../tools/asset-forge/src/recipes/valkyrie_lmp1.rs) | exists (hero library) |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | exists |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md): `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `velocity`, `drivetrain`, `car_ordinal`, `power` | exists |
| Goldens | `tests/golden/images/ValkyrieLmp1_0[1-4]_*.png` and `ValkyrieLmp1_hood_0[1-4]_*.png` | written by main's regeneration on WSL lavapipe (`b9e65d5f`, 2026-11-30), after the merge; the thread wrote none |
| Handover shots | `docs/handover-shots/cluster-valkyrie_lmp1-*.png` | six files |
| Renders | the thread's at `D:\FH6\shared\scratch\from-e_2026-12-08\fh6-scratch\valkyrie\final\` (moved from `E:\fh6-scratch` on 2026-12-08; `f_brand`, `f_name`, `f_both`, `f_off`); the audit's at `D:\FH6\audit\2026-12-01\renders\ValkyrieLmp1\` | outside git |
| `D:\FH6\dashes\valkyrie_lmp1\research\` | copies of RESEARCH, HANDOVER, README, spec and the branch worktree's module folder | exists |
| `D:\FH6\dashes\valkyrie_lmp1\boards\` | no board export copied yet | empty |
| `D:\FH6\dashes\valkyrie_lmp1\masters\` | asset-forge outputs and the branch runtime set | exists |
| `D:\FH6\dashes\valkyrie_lmp1\renders\` | mockups, goldens from `main`, handover shots, the thread's scratch | exists |
| `D:\FH6\dashes\valkyrie_lmp1\review\` | review images (cvd cockpit and hood, flash, board, mirror) | exists |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Hypercar is number 2 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
