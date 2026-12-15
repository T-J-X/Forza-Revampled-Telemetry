# AmgMbuxSupersport: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The dash's real work is on the branch `claude/project-thread-yw1el9` (draft PR #21): read `RESEARCH.md` (its "Deliberate changes" first), `HANDOVER.md` and `README.md` there (they are not on `main` yet), and the `Shared AMG MBUX notes` in [AmgMbuxSuperscreen's RESEARCH.md](../amg_mbux_superscreen/RESEARCH.md).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `AmgMbuxSupersport` (round rev counter), `amg_mbux_supersport` |
| Build # and catalog row | build #11, catalog row 49 |
| Category and shelf | Supercar, shelf 1 of 8 (`catalog.rs`): the category's lead dash |
| Family | Modern Digital 2027, spec [modern-digital.md](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation`: rebuild the AMG-only Supersport menu of the second-generation MBUX driver display (AMG GT C192, SL R232, C 63 S E Performance) as closely as the sources allow, so an owner recognises it; every deliberate change listed |
| Views | cockpit only |
| Pattern-setter | no |
| Status on `main`, 2026-12-01 | ◐ in progress: `mod.rs` on `main` is still the shared scaffold; the built module is on the branch |

## Who leads

Design Council hat **3B** (the phase 7 mapping for Modern Digital, GT7 and motorsport). Root AGENTS.md names `Gt7HoodPro`, the family's pattern-setter, under 3B; its hood mandate (frameless swept tach, gear/speed pod, tyre slip, G meter) does not apply here. For this dash 3B owns the Penpot page, the signature moments and the design section of the closing review, and holds the real display as the first authority.

## Rules that bind it

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: five goldens and the references before Penpot, and the reuse gate (this thread did both only after boards v1 to v3; reported, cannot be fixed afterwards).
- DESIGN_BAR §2, the AMG MBUX rule: no housing slab (`housing::default_for` is `Some(false)`); detached parts on `#000000`; default accent **electric blue**, the one AMG exception (red only in the `warning` role); no literal colours in `draw()`; dropped slots replaced by original telemetry-driven ideas ("MBUX but better"), never dead spacers or fake numbers.
- DESIGN_BAR §4: the red gate's state comes from the rpm on the threshold frame (with 150 rpm hysteresis); readouts held by `Hysteresis`; static parts at or under 0.20 relative luminance.
- DESIGN_BAR §5: `bezel::over_clear` for translucent parts over clear pixels; parked and dimmed GPU cost; goldens on lavapipe in WSL only.
- Family spec: the scale belongs to the car (mapped from the driven car's max rpm); red is not structure except in the AMG dashes; frameless, edges from rims, keylines and fall-off.
- Target rule (`recreation`): a feature inventory of the real display and every deliberate change listed; "where the frames and this brief disagree, the frames win" (brief). The second-generation display is a blue tunnel with mirrored rev scales and fire walls, so the tunnel replaces the brief's first-generation round rev counter with wings.
- Category line ("A render must show"): a named car whose recognisable display parts are there; a production screen, not a race logger.
- CATALOG "The five AMG dashes": recreate exactly one real display; only this dash has the torque and power wings; no AMG or Mercedes mark (the logo zone shows the driven car's brand or the custom name); red is a steady ramp; `RESEARCH.md` opens with the deliberate changes.
- CATALOG "Flash and telemetry": torque is not a verified field, so the left value is derived, τ = P·60 ÷ (2π·rpm), and labelled `MODEL`.
- Maths row: "one round rev counter between two wings · the torque and power wings" (the identity row of the AMG table; no physical model).
- Brief Risk line: no invention before the frame grabs are in `RESEARCH.md`; secondary parts stay at rank 4 luminance and never bloom; nothing red flashes and red is never the only cue; perf estimate 0.15 ms.

## TJX's words

On this dash, recorded in the branch's `README.md` (board v4, 2026-11-29): "the design is close but research more yesterday you had it 1 for 1 but even better", then "you are so close genius".

On this dash, recorded as "TJS" in the branch's `RESEARCH.md` (2026-11-28):
- 08:56, on the reference sheet: "The top blue is what we're after".
- 09:22–09:23, on the rev line in the GT 63 photo: "Can you see that almost fire spark it has on the line", "Rippling", "Intergaetr it and make it better".
- 09:52, on board v2: "We don't need the top rev limiter but we're getting close look back at the Mercedes ripple and give some space depth the mph and number I front of the gear".
- 09:12: asked for a much bolder speed (RESEARCH.md paraphrases it; no exact words are recorded).

On all MBUX dashes, recorded as "TJS" in the branch's `RESEARCH.md` and in CLUSTER_PROMPT.md:
- 2026-11-28 06:24: "Red, like the real display" (for the red AMG dashes; this one is blue).
- 2026-11-28 07:07: "what MBUX is but better".
- 2026-11-28 08:18: "You just drop them and fill with something else like imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter".
- 2026-11-28 (CLUSTER_PROMPT.md): "So many ideas you had when researching why am I doing this".

On the AMG set, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md): 2026-11-28, "multi versions of AMG MBUX i love this", "each version i want as close as possible".

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md): 2026-11-27, "exactly we want 2027 future not anything less just modern in all fairness"; and from CLUSTER_PROMPT.md, 2026-11-28, "never ever dont we always make in penpot first then code ?".

## What it must never look like

- An MBUX that does not look like MBUX (tjx-verdicts "Rejected": "looks nothing like MBUX", "It looks nothing like how it should"), and equally a part-for-part copy with no ideas of its own ("still not 100% the same" was on copies; the bar is "1 for 1 but even better").
- `AmgMbuxSuperscreen`'s look: its red sky tunnel, dusk clouds and grey round rings. This dash keeps the blue tunnel, hills (not clouds), mirrored horizontal rev scales with orange fire walls, the lit lane floor and thin outer torque and power arcs (RESEARCH.md sibling table). Also not `AmgMbuxClassic` (tube dials), `AmgMbuxTrackPace` (timing, map), `AmgOneF1` (shift lights), `RevueltoCorsa`, `MclarenSlimDisplay`, `AeroSmokeTunnel`.
- Today's 2022–25 production display and nothing more (closing design critique TV6, review/closing, 2026-12-01).
- A Blender relief that reads as flat navy vector panels, and hills that read as cyan line traces (direction check V17, closing AHP4 and design critique F2).
- Anything that strobes: the dash has no shift strip (TJS 09:52), so nothing flashes; the limiter is a steady state.
- The game's screen showing through the right arc past the scrim (panel 16, design critique B5).
- Labels the glance cannot read: "x1000/min" on the orange wall at the limiter, "MODEL", the arc-end labels (audit; orchestrator finding 1; accessibility review).

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment, as built (the real display wins over the brief): the fire walls travel from the vanishing point to the viewer with rpm; at the shift point they enter the red gate, which burns steady, and their fronts whiten; the plasma ribbon swells and pinches along the lit rev line; the torque and power arcs keep peak ticks; on an upshift the three-gear strip rolls to the new gear.
- Recognisable parts: the blue tunnel with the dot screen, mirrored inside-to-outside rev scales (0 1 2 4 6 … end), orange fire walls, the lit lane floor, the outer torque (left) and power (right) arcs, the bold speed on its hairline shelf, the orange gear with its `M` tag.
- `geom.rs` tests assert the scale map (the 8,000 rpm photo: red from 6,800, idle 750 just inside 1) and the extreme-car table (5,000 to 20,000 rpm, corrupt input) from RESEARCH.md "Scale across car specs".
- The option `config.extra["AmgMbuxSupersportCentre"]` (`gear`, `gforce`, `engine`) works in the OSD.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | `RESEARCH.md` on branch `claude/project-thread-yw1el9` | written 2026-11-28, third pass 2026-11-29; not on `main` |
| Handover (draft) | `HANDOVER.md` on the branch | direction check recorded (go with changes); closing review not yet in it |
| Geometry | `geom.rs` on the branch | zone table, `RevScale`, torque from power, wedge rows |
| Brief | [spec.md](spec.md) (CATALOG wins) | copy of the brief |
| Reference photos | `D:\FH6\dashes\amg_mbux_supersport\research\references\` | 30 photos and `sources.md`, mirrored from Drive `amg_mbux_supersport/references/` |
| Penpot page | `07 · AmgMbuxSupersport`, IDs in the branch's `README.md`, `HANDOVER.md` and [SKILLS.md](SKILLS.md) | boards v1 to v5 |
| Board exports | Drive `amg_mbux_supersport/board_v1/` to `board_v3/`, copied to `D:\FH6\dashes\amg_mbux_supersport\masters\google-drive\board_v1\` to `board_v3\`; branch `mockups/AmgMbuxSupersport/board/` (`v5_02_mid_cruise.png`, `v5_03_redline.png`, copied under `renders\slot-2-supersport\`) | v4 exports and v5 01 and 04 not found on D:; D: `boards\` empty |
| 4K masters | `D:\FH6\dashes\amg_mbux_supersport\masters\` (Google Drive is the fallback) | hills panorama, tunnel passes, runtime files and prebuild copied 2026-12-01 |
| Runtime assets | [assets/clusters/amg_mbux_supersport/](../../../../../assets/clusters/amg_mbux_supersport/) | `prebuild/` on `main`; `hills_*`, `tunnel_*`, `ASSETS.md` on the branch only |
| Prebuild kit | [prebuild/manifest.json](../../../../../assets/clusters/amg_mbux_supersport/prebuild/manifest.json) | 6 computed items |
| Recipe | [amg_mbux_supersport.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_supersport.rs) | empty body on `main`; ComfyUI hills and Blender tunnel on the branch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | 9 prebuild rows |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row on `main`; the branch's row adds `idle_rpm` (HANDOVER.md; `boost` left out because no gate scenario picks the engine page) |
| Goldens | `tests/golden/images/AmgMbuxSupersport_0{1..4}_*.png` | scaffold on `main`; rewritten on WSL lavapipe in the branch worktree on 2026-12-01, uncommitted |
| Golden copies | `D:\FH6\dashes\amg_mbux_supersport\renders\goldens-main\` | the 4 scaffold goldens |
| Review renders | branch worktree `mockups/AmgMbuxSupersport/` (review, closing, blind); `D:\FH6\dashes\amg_mbux_supersport\renders\` | copied 2026-12-01 |
| Closing skill findings | branch worktree `mockups/AmgMbuxSupersport/review/closing/` | written 2026-12-01 on head f60900f |

## Organisation and gates (2026-12-09)

- **Organisation:** the Project Lead runs the programme; its staff are Lead · Design (reviewers), Lead · Tracking, Lead · Efficiency & models and Lead · TJX desk; the Tools chats are ComfyUI, Blender, Penpot and Asset check. The roster with session ids is the "Organisation (2026-12-09)" section of the root [AGENTS.md](../../../../../AGENTS.md); open design and rule calls go to Lead · Design, not to TJX.
- Category priority (TJX): Supercar is number 4 of the first four (Motorsport, Hypercar, Apple Vision, Supercar); its 3070 jobs and asset checks go first.
- **Asset gate:** every 4K master of this dash passes Tools · Asset check (A1 to A10) before the dash uses it. The answer is PASS or BACK with crops; a BACK master is redone, never used.
- **Review panel:** the six seats run in parallel, then the checker (root [AGENTS.md](../../../../../AGENTS.md) rule 12).
- **OSD:** the carousel lists only shipped dashes (the Done rule of `CATALOG.md`), so this dash appears there once it is merged.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own. (TJX, 2026-12-09: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad.")
- **Pipeline and review loop:** One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
- **Done line:** every line RL1 to RL22 is answered yes, NOT ASSESSED with its reason, or reported in the handover; none is a silent no.
